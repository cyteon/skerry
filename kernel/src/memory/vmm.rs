use core::sync::atomic::{AtomicU64, Ordering};

use limine::{memmap, request::ExecutableAddressRequest};
use x86_64::{PhysAddr, VirtAddr, registers::control::Cr3};

use crate::{
    arch::paging,
    memory::{
        phys_to_virt,
        pmm::{self, PAGE_SIZE},
    },
};

#[unsafe(link_section = ".requests")]
static EXEC_ADDR: ExecutableAddressRequest = ExecutableAddressRequest::new();

unsafe extern "C" {
    static __text_start: u8;
    static __text_end: u8;
    static __rodata_start: u8;
    static __rodata_end: u8;
    static __data_start: u8;
    static __data_end: u8;
}

static ROOT_TABLE: AtomicU64 = AtomicU64::new(0);

const KERNEL_STACK_BASE: u64 = 0xffff_b000_0000_0000;
static NEXT_STACK: AtomicU64 = AtomicU64::new(KERNEL_STACK_BASE);

fn map_kernel_range(
    root: PhysAddr,
    start: u64,
    end: u64,
    flags: u64,
    virt_base: u64,
    phys_base: u64,
) {
    let start = start & !(PAGE_SIZE - 1);
    let end = (end + PAGE_SIZE - 1) & !(PAGE_SIZE - 1);

    let mut virt = start;
    while virt < end {
        let phys = phys_base + virt - virt_base;

        paging::map_page(root, VirtAddr::new(virt), PhysAddr::new(phys), flags)
            .expect("failed to map kernel range");

        virt += PAGE_SIZE;
    }
}

pub fn init() {
    let exec_addr = EXEC_ADDR.response().expect("no executable address");
    let virt_base = exec_addr.virtual_base;
    let phys_base = exec_addr.physical_base;

    crate::debug!(
        "kernel virt base {:#x}, phys base {:#x}",
        virt_base,
        phys_base
    );

    let root = pmm::alloc_frame_zeroed().expect("no frame for root table");

    map_kernel_range(
        root,
        unsafe { &__text_start as *const _ as u64 },
        unsafe { &__text_end as *const _ as u64 },
        0,
        virt_base,
        phys_base,
    );

    map_kernel_range(
        root,
        unsafe { &__rodata_start as *const _ as u64 },
        unsafe { &__rodata_end as *const _ as u64 },
        paging::NO_EXECUTE,
        virt_base,
        phys_base,
    );

    map_kernel_range(
        root,
        unsafe { &__data_start as *const _ as u64 },
        unsafe { &__data_end as *const _ as u64 },
        paging::WRITABLE | paging::NO_EXECUTE,
        virt_base,
        phys_base,
    );

    map_hhdm(root);
    paging::activate(root);

    self_test(root);

    crate::info!("vmm initialized");
    ROOT_TABLE.store(root.as_u64(), Ordering::Relaxed);

    crate::info!("mapped user stack");
}

fn map_hhdm(root: PhysAddr) {
    for entry in pmm::memory_map() {
        if entry.type_ == memmap::MEMMAP_RESERVED || entry.type_ == memmap::MEMMAP_BAD_MEMORY {
            continue;
        }

        let start = entry.base & !(PAGE_SIZE - 1);
        let end = (entry.base + entry.length + PAGE_SIZE - 1) & !(PAGE_SIZE - 1);

        let mut addr = start;
        while addr < end {
            let phys = PhysAddr::new(addr);

            let result = paging::map_page(
                root,
                phys_to_virt(phys),
                phys,
                paging::WRITABLE | paging::NO_EXECUTE,
            );

            if let Err(paging::MapError::OutOfMemory) = result {
                panic!("failed to map hhdm: out of memory");
            }

            addr += PAGE_SIZE;
        }
    }
}

fn self_test(root: PhysAddr) {
    let init_virt = VirtAddr::new(init as u64);
    assert_eq!(
        paging::translate_in(root, init_virt),
        paging::translate(init_virt)
    );

    let text_virt = VirtAddr::new("kaboom".as_ptr() as u64);
    assert_eq!(
        paging::translate_in(root, text_virt),
        paging::translate(text_virt)
    );

    crate::info!("vmm self-test complete");
}

pub fn kernel_root() -> PhysAddr {
    PhysAddr::new(ROOT_TABLE.load(Ordering::Relaxed))
}

pub fn current_root() -> PhysAddr {
    Cr3::read().0.start_address()
}

pub fn alloc_kernel_stack(pages: u64) -> VirtAddr {
    // one guard page
    let guard = NEXT_STACK.fetch_add((pages + 1) * PAGE_SIZE, Ordering::Relaxed);
    let bottom = guard + PAGE_SIZE;
    let top = bottom + pages * PAGE_SIZE;

    for i in 0..pages {
        let frame = pmm::alloc_frame_zeroed().expect("no frame for kernel stack");

        paging::map_page(
            kernel_root(),
            VirtAddr::new(bottom + i * PAGE_SIZE),
            frame,
            paging::WRITABLE | paging::NO_EXECUTE,
        )
        .expect("failed to map kernel stack page");
    }

    VirtAddr::new(top)
}

pub fn new_addr_space() -> PhysAddr {
    let root = pmm::alloc_frame_zeroed().expect("no frame for new address space");

    unsafe {
        let src = phys_to_virt(kernel_root()).as_ptr::<u64>();
        let dst = phys_to_virt(root).as_mut_ptr::<u64>();

        core::ptr::copy_nonoverlapping(src.add(256), dst.add(256), 256);
    }

    root
}
