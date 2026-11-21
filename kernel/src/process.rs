use core::sync::atomic::{AtomicU64, Ordering};

use x86_64::VirtAddr;

use crate::{
    arch::{paging, usermode},
    elf::{self, USER_STACK_PAGES, USER_STACK_TOP},
    memory::{
        pmm::{self, PAGE_SIZE},
        vmm,
    },
};

const IMAGE_START: u64 = 0x40_0000;
static ELF_END: AtomicU64 = AtomicU64::new(IMAGE_START);

pub fn launch(elf: &[u8]) -> ! {
    remap_pages();

    let root = vmm::kernel_root();
    let (entry, end) = elf::load(elf, root).expect("failed to load elf");
    ELF_END.store(end, Ordering::Relaxed);

    usermode::enter(entry.as_u64(), USER_STACK_TOP);
}

fn remap_pages() {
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

    for i in 1..=USER_STACK_PAGES {
        let frame = pmm::alloc_frame_zeroed().expect("no frame for user stack");

        paging::map_page(
            root,
            VirtAddr::new(USER_STACK_TOP - i * PAGE_SIZE),
            frame,
            paging::WRITABLE | paging::NO_EXECUTE | paging::USER_ACCESSIBLE,
        )
        .expect("failed to map user stack page");
    }
}
