use core::alloc::{GlobalAlloc, Layout};

use alloc::{boxed::Box, string::String, vec};
use spin::Mutex;
use x86_64::VirtAddr;

use crate::{
    arch::paging,
    memory::{pmm, vmm},
};

pub const HEAP_START: u64 = 0xffff_c000_0000_0000;
pub const HEAP_SIZE: u64 = 32 * 1024 * 1024;

pub struct Heap {
    next: u64,
    end: u64,
}

pub struct Locked<T>(Mutex<T>);

impl<T> Locked<T> {
    pub const fn new(value: T) -> Self {
        Self(Mutex::new(value))
    }
}

impl Heap {
    pub const fn new() -> Self {
        Self { next: 0, end: 0 }
    }

    pub fn init(&mut self, start: u64, size: u64) {
        self.next = start;
        self.end = start + size;
    }

    pub fn alloc(&mut self, layout: Layout) -> *mut u8 {
        let start = (self.next + layout.align() as u64 - 1) & !(layout.align() as u64 - 1);
        let end = start + layout.size() as u64;

        if end > self.end {
            return core::ptr::null_mut();
        }

        self.next = end;
        start as *mut u8
    }
}

unsafe impl GlobalAlloc for Locked<Heap> {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        self.0.lock().alloc(layout)
    }

    unsafe fn dealloc(&self, _ptr: *mut u8, _layout: Layout) {
        // todo
    }
}

#[global_allocator]
static HEAP: Locked<Heap> = Locked::new(Heap::new());

pub fn init() {
    let root = vmm::kernel_root();

    let mut addr = HEAP_START;
    while addr < HEAP_START + HEAP_SIZE {
        let frame = pmm::alloc_frame().expect("no frame for heap");

        paging::map_page(
            root,
            VirtAddr::new(addr),
            frame,
            paging::WRITABLE | paging::NO_EXECUTE,
        )
        .expect("failed to map heap page");

        addr += pmm::PAGE_SIZE;
    }

    HEAP.0.lock().init(HEAP_START, HEAP_SIZE);
    self_test();

    crate::info!("heap initialized");
}

fn self_test() {
    let string = String::from("Hello, world!");
    assert_eq!(string, "Hello, world!");

    let vec = vec![1, 2, 3, 4, 5];
    assert_eq!(vec, [1, 2, 3, 4, 5]);

    let boxxed = Box::new(42);
    assert_eq!(*boxxed, 42);

    crate::info!("heap self-test complete");
}
