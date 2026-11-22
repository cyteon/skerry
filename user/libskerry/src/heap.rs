use core::{
    alloc::{GlobalAlloc, Layout},
    sync::atomic::{AtomicUsize, Ordering},
};

use crate::syscall;

pub struct Heap {
    next: AtomicUsize,
    end: AtomicUsize,
}

unsafe impl GlobalAlloc for Heap {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let mut next = self.next.load(Ordering::Relaxed);
        let mut end = self.end.load(Ordering::Relaxed);

        if next == 0 {
            let Some(frame) = syscall::sbrk(0) else {
                return core::ptr::null_mut();
            };

            next = frame as usize;
            end = next;
        }

        let start = (next + layout.align() - 1) & !(layout.align() - 1);
        let alloc_end = start + layout.size();

        if alloc_end > end {
            let increment = (alloc_end - end).next_multiple_of(4096);

            if syscall::sbrk(increment as isize).is_none() {
                return core::ptr::null_mut();
            }

            end += increment;
        }

        self.next.store(alloc_end, Ordering::Relaxed);
        self.end.store(end, Ordering::Relaxed);
        start as *mut u8
    }

    unsafe fn dealloc(&self, _ptr: *mut u8, _layout: Layout) {}
}

#[global_allocator]
static HEAP: Heap = Heap {
    next: AtomicUsize::new(0),
    end: AtomicUsize::new(0),
};
