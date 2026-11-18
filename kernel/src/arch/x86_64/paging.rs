use x86_64::{
    PhysAddr, VirtAddr,
    instructions::tlb,
    registers::control::{Cr3, Cr3Flags},
    structures::paging::PhysFrame,
};

use crate::memory::{phys_to_virt, pmm::alloc_frame_zeroed};

pub const PRESENT: u64 = 1 << 0;
pub const WRITABLE: u64 = 1 << 1;
pub const USER_ACCESSIBLE: u64 = 1 << 2;
pub const NO_CACHE: u64 = 1 << 4;
pub const HUGE: u64 = 1 << 7;
pub const NO_EXECUTE: u64 = 1 << 63;

const ADDR_MASK: u64 = 0x000F_FFFF_FFFF_F000;

pub fn activate(root: PhysAddr) {
    let frame = PhysFrame::containing_address(root);
    unsafe { Cr3::write(frame, Cr3Flags::empty()) };

    crate::info!("activated page table at {:#x}", root);
}

fn index(virt: VirtAddr, level: u8) -> usize {
    let shift = 12 + 9 * (level as u64 - 1);
    ((virt.as_u64() >> shift) & 0x1FF) as usize
}

fn read_entry(table: PhysAddr, index: usize) -> u64 {
    let ptr = phys_to_virt(table).as_ptr::<u64>();
    unsafe { ptr.add(index).read() }
}

pub fn translate_in(root: PhysAddr, virt: VirtAddr) -> Option<PhysAddr> {
    let mut table = root;

    for level in (1..=4).rev() {
        let entry = read_entry(table, index(virt, level));

        if entry & PRESENT == 0 {
            return None;
        }

        let addr = entry & ADDR_MASK;
        let shift = 12 + 9 * (level as u64 - 1);

        let is_leaf = level == 1 || (entry & HUGE != 0 && (level == 2 || level == 3));

        if is_leaf {
            let mask = (1 << shift) - 1;
            let offset = virt.as_u64() & mask;
            return Some(PhysAddr::new((addr & !mask) | offset));
        }

        table = PhysAddr::new(addr);
    }

    None
}

pub fn translate(virt: VirtAddr) -> Option<PhysAddr> {
    let root = Cr3::read().0.start_address();
    translate_in(root, virt)
}

fn write_entry(table: PhysAddr, index: usize, entry: u64) {
    let ptr = phys_to_virt(table).as_mut_ptr::<u64>();
    unsafe { ptr.add(index).write(entry) };
}

fn next_table(table: PhysAddr, index: usize, user: bool) -> Option<PhysAddr> {
    let entry = read_entry(table, index);
    let user_flag = if user { USER_ACCESSIBLE } else { 0 };

    if entry & PRESENT == 0 {
        let frame = alloc_frame_zeroed()?;
        let entry = frame.as_u64() | PRESENT | WRITABLE | user_flag;
        write_entry(table, index, entry);

        return Some(frame);
    }

    if entry & user_flag != user_flag {
        write_entry(table, index, entry | user_flag);
    }

    Some(PhysAddr::new(entry & ADDR_MASK))
}

fn next_table_no_create(table: PhysAddr, index: usize) -> Option<PhysAddr> {
    let entry = read_entry(table, index);

    if entry & PRESENT == 0 {
        return None;
    }

    if entry & HUGE != 0 {
        return None;
    }

    Some(PhysAddr::new(entry & ADDR_MASK))
}

pub fn unmap_page(root: PhysAddr, virt: VirtAddr) -> Option<PhysAddr> {
    let l3 = next_table_no_create(root, index(virt, 4))?;
    let l2 = next_table_no_create(l3, index(virt, 3))?;
    let l1 = next_table_no_create(l2, index(virt, 2))?;

    let i = index(virt, 1);
    let entry = read_entry(l1, i);

    if entry & PRESENT == 0 {
        return None;
    }

    let phys = PhysAddr::new(entry & ADDR_MASK);
    write_entry(l1, i, 0);
    tlb::flush(virt);

    Some(phys)
}

#[derive(Debug)]
pub enum MapError {
    OutOfMemory,
    AlreadyMapped,
}

pub fn map_page(
    root: PhysAddr,
    virt: VirtAddr,
    phys: PhysAddr,
    flags: u64,
) -> Result<(), MapError> {
    let user = flags & USER_ACCESSIBLE != 0;
    let l3 = next_table(root, index(virt, 4), user).ok_or(MapError::OutOfMemory)?;
    let l2 = next_table(l3, index(virt, 3), user).ok_or(MapError::OutOfMemory)?;
    let l1 = next_table(l2, index(virt, 2), user).ok_or(MapError::OutOfMemory)?;

    let i = index(virt, 1);
    let entry = read_entry(l1, i);

    if entry & PRESENT != 0 {
        return Err(MapError::AlreadyMapped);
    }

    let entry = phys.as_u64() | flags | PRESENT;
    write_entry(l1, i, entry);

    Ok(())
}
