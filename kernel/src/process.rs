use core::sync::atomic::{AtomicU64, Ordering};

use spin::MutexGuard;
use x86_64::{PhysAddr, VirtAddr};

use crate::{
    arch::{paging, usermode},
    elf::{self, USER_STACK_PAGES, USER_STACK_TOP},
    fs::{self, RamFs},
    lib::fds,
    memory::{
        phys_to_virt,
        pmm::{self, PAGE_SIZE},
        vmm,
    },
};

const IMAGE_START: u64 = 0x40_0000;
static ELF_END: AtomicU64 = AtomicU64::new(IMAGE_START);

const HEAP_MAX: u64 = 32 * 1024 * 1024;
static HEAP_START: AtomicU64 = AtomicU64::new(IMAGE_START);
static HEAP_END: AtomicU64 = AtomicU64::new(IMAGE_START);

pub fn launch(fs: MutexGuard<'_, RamFs>, ino: usize, args: &[u8]) -> ! {
    let elf = fs.data(ino).expect("failed to get file data");
    fds::reset();

    let args_frame = remap_pages();
    let offset = PAGE_SIZE - args.len() as u64;

    unsafe {
        let dest = phys_to_virt(args_frame) + offset;
        core::ptr::copy_nonoverlapping(args.as_ptr(), dest.as_mut_ptr(), args.len());
    }

    let args_ptr = USER_STACK_TOP - args.len() as u64;
    let rsp = args_ptr & !0xF;

    let root = vmm::kernel_root();
    let (entry, end) = elf::load(elf, root).expect("failed to load elf");

    ELF_END.store(end, Ordering::Relaxed);
    HEAP_START.store(end, Ordering::Relaxed);
    HEAP_END.store(end, Ordering::Relaxed);

    drop(fs);

    usermode::enter(entry.as_u64(), rsp, args_ptr, args.len() as u64);
}

fn remap_pages() -> PhysAddr {
    let root = vmm::kernel_root();
    let elf_end = ELF_END.swap(IMAGE_START, Ordering::Relaxed);

    let mut page = IMAGE_START;
    while page < elf_end {
        let _ = paging::unmap_page(root, VirtAddr::new(page));
        page += PAGE_SIZE;
    }

    let mut page = USER_STACK_TOP - USER_STACK_PAGES * PAGE_SIZE;
    while page < USER_STACK_TOP {
        let _ = paging::unmap_page(root, VirtAddr::new(page));
        page += PAGE_SIZE;
    }

    let mut page = HEAP_START.load(Ordering::Relaxed);
    while page < HEAP_END.load(Ordering::Relaxed) {
        let _ = paging::unmap_page(root, VirtAddr::new(page));
        page += PAGE_SIZE;
    }

    let mut args_frame = PhysAddr::new(0);
    for i in 1..=USER_STACK_PAGES {
        let frame = pmm::alloc_frame_zeroed().expect("no frame for user stack");

        paging::map_page(
            root,
            VirtAddr::new(USER_STACK_TOP - i * PAGE_SIZE),
            frame,
            paging::WRITABLE | paging::NO_EXECUTE | paging::USER_ACCESSIBLE,
        )
        .expect("failed to map user stack page");

        if i == 1 {
            args_frame = frame;
        }
    }

    args_frame
}

pub fn launch_shell() -> ! {
    let fs = fs::FS.lock();
    let ino = fs.lookup("/bin/shell").expect("shell not found");

    launch(fs, ino, b"");
}

pub fn sbrk(increment: u64) -> i64 {
    let start = HEAP_START.load(Ordering::Relaxed);
    let old_end = HEAP_END.load(Ordering::Relaxed);

    let increment = (increment + PAGE_SIZE - 1) & !(PAGE_SIZE - 1);
    let new_end = old_end + increment;

    if new_end - start > HEAP_MAX {
        return skerry_abi::ERR_NO_MEM;
    }

    let root = vmm::kernel_root();
    let mut page = old_end;

    while page < new_end {
        let frame = pmm::alloc_frame_zeroed().expect("no frame for heap");

        paging::map_page(
            root,
            VirtAddr::new(page),
            frame,
            paging::WRITABLE | paging::NO_EXECUTE | paging::USER_ACCESSIBLE,
        )
        .expect("failed to map heap page");

        page += PAGE_SIZE;
    }

    HEAP_END.store(new_end, Ordering::Relaxed);
    old_end as i64
}
