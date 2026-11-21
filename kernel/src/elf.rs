use limine::request::ModulesRequest;
use x86_64::{PhysAddr, VirtAddr};

use crate::{
    arch::paging,
    memory::{
        phys_to_virt,
        pmm::{self, PAGE_SIZE},
    },
};

#[derive(Debug)]
pub enum ElfError {
    TooShort,
    BadMagic,
    Unsupported,
    BadSegment,
    OutOfMemory,
}

#[unsafe(link_section = ".requests")]
pub static MODULES: ModulesRequest = ModulesRequest::new();

pub const USER_END: u64 = 0x0000_8000_0000_0000;
pub const USER_STACK_TOP: u64 = 0x0000_7fff_ffff_0000;
pub const USER_STACK_PAGES: u64 = 16;

pub fn load(elf: &[u8], root: PhysAddr) -> Result<(VirtAddr, u64), ElfError> {
    let magic = elf.get(0..4).ok_or(ElfError::TooShort)?;
    if magic != b"\x7fELF" {
        return Err(ElfError::BadMagic);
    }

    let class = elf.get(4).ok_or(ElfError::TooShort)?;
    if *class != 2 {
        return Err(ElfError::Unsupported);
    }

    let data = elf.get(5).ok_or(ElfError::TooShort)?;
    if *data != 1 {
        return Err(ElfError::Unsupported);
    }

    let type_ = elf.get(16..18).ok_or(ElfError::TooShort)?;
    if type_ != b"\x02\x00" {
        return Err(ElfError::Unsupported);
    }

    let machine = elf.get(18..20).ok_or(ElfError::TooShort)?;
    if machine != b"\x3e\x00" {
        return Err(ElfError::Unsupported);
    }

    let entry_bytes = elf.get(24..32).ok_or(ElfError::TooShort)?;
    let entry = u64::from_le_bytes(entry_bytes.try_into().unwrap());

    let phoff_bytes = elf.get(32..40).ok_or(ElfError::TooShort)?;
    let phoff = u64::from_le_bytes(phoff_bytes.try_into().unwrap());

    let phentsize_bytes = elf.get(54..56).ok_or(ElfError::TooShort)?;
    let phentsize = u16::from_le_bytes(phentsize_bytes.try_into().unwrap());

    if phentsize != 56 {
        return Err(ElfError::Unsupported);
    }

    let phnum_bytes = elf.get(56..58).ok_or(ElfError::TooShort)?;
    let phnum = u16::from_le_bytes(phnum_bytes.try_into().unwrap());

    let mut max_end = 0;
    for i in 0..phnum as u64 {
        let ph = (phoff + i * phentsize as u64) as usize;
        let header = elf
            .get(ph..ph + phentsize as usize)
            .ok_or(ElfError::TooShort)?;

        let p_type = u32::from_le_bytes(header[0..4].try_into().unwrap());
        if p_type != 1 {
            continue;
        }

        let flags = u32::from_le_bytes(header[4..8].try_into().unwrap());
        let offset = u64::from_le_bytes(header[8..16].try_into().unwrap());
        let vaddr = u64::from_le_bytes(header[16..24].try_into().unwrap());
        let filesz = u64::from_le_bytes(header[32..40].try_into().unwrap());
        let memsz = u64::from_le_bytes(header[40..48].try_into().unwrap());

        let end = load_segment(elf, root, flags as u64, offset, vaddr, filesz, memsz);
        if end > max_end {
            max_end = end;
        }
    }

    if entry >= USER_END {
        return Err(ElfError::BadSegment);
    }

    Ok((VirtAddr::new(entry), max_end))
}

fn load_segment(
    elf: &[u8],
    root: PhysAddr,
    flags: u64,
    offset: u64,
    vaddr: u64,
    filesz: u64,
    memsz: u64,
) -> u64 {
    let start = vaddr & !(PAGE_SIZE - 1);
    let end = (vaddr + memsz + PAGE_SIZE - 1) & !(PAGE_SIZE - 1);

    let mut page = start;
    while page < end {
        let frame = pmm::alloc_frame_zeroed().expect("no frame for elf segment");

        let copy_start = page.max(vaddr);
        let copy_end = (page + PAGE_SIZE).min(vaddr + filesz);

        if copy_start < copy_end {
            let file_pos = (offset + (copy_start - vaddr)) as usize;
            let frame_pos = (copy_start - page) as usize;

            let copy_len = (copy_end - copy_start) as usize;
            let frame_ptr = phys_to_virt(frame).as_mut_ptr::<u8>();

            unsafe {
                core::ptr::copy_nonoverlapping(
                    elf.as_ptr().add(file_pos),
                    frame_ptr.add(frame_pos),
                    copy_len,
                )
            };
        }

        let mut page_flags = paging::USER_ACCESSIBLE;

        if flags & 2 != 0 {
            page_flags |= paging::WRITABLE;
        }

        if flags & 1 == 0 {
            page_flags |= paging::NO_EXECUTE;
        }

        paging::map_page(root, VirtAddr::new(page), frame, page_flags)
            .expect("failed to map elf segment");

        page += PAGE_SIZE;
    }

    end
}

pub fn load_module(path: &str) -> Option<&'static [u8]> {
    let modules = MODULES.response().unwrap().modules();

    for file in modules {
        let fp = file.path();
        if fp == path {
            return Some(file.data());
        }
    }

    None
}
