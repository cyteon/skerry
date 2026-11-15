use core::sync::atomic::{AtomicU64, Ordering};

use limine::{
    memmap::MEMMAP_USABLE,
    request::{HhdmRequest, MemmapRequest},
};
use spin::Mutex;
use x86_64::{PhysAddr, VirtAddr};

#[unsafe(link_section = ".requests")]
static HHDM: HhdmRequest = HhdmRequest::new();
#[unsafe(link_section = ".requests")]
static MEMORY_MAP: MemmapRequest = MemmapRequest::new();

static HHDM_OFFSET: AtomicU64 = AtomicU64::new(0);

pub struct FrameAllocator {
    head: Option<PhysAddr>,
    free: usize,
}

static FRAME_ALLOCATOR: Mutex<FrameAllocator> = Mutex::new(FrameAllocator {
    head: None,
    free: 0,
});

impl FrameAllocator {
    fn free(&mut self, frame: PhysAddr) {
        let next = self.head.map_or(0, |addr| addr.as_u64());
        let ptr = phys_to_virt(frame).as_mut_ptr::<u64>();

        unsafe { ptr.write(next) };

        self.head = Some(frame);
        self.free += 1;
    }

    fn alloc(&mut self) -> Option<PhysAddr> {
        let frame = self.head?;

        let next = unsafe { phys_to_virt(frame).as_ptr::<u64>().read() };

        self.head = if next == 0 {
            None
        } else {
            Some(PhysAddr::new(next))
        };

        self.free -= 1;

        Some(frame)
    }
}

const PAGE_SIZE: u64 = 4096;

pub fn init() {
    let hhdm_offset = HHDM.response().expect("no hhdm").offset;

    crate::debug!("hhdm offset: {:#x}", hhdm_offset);
    HHDM_OFFSET.store(hhdm_offset, Ordering::Relaxed);

    let memory_map = MEMORY_MAP.response().expect("no memory map");
    let entries = memory_map.entries();

    let mut allocator = FRAME_ALLOCATOR.lock();

    for entry in entries {
        if entry.type_ != MEMMAP_USABLE {
            continue;
        }

        let start = (entry.base.max(0x10_0000) + PAGE_SIZE - 1) & !(PAGE_SIZE - 1);
        let end = (entry.base + entry.length) & !(PAGE_SIZE - 1);

        let mut addr = start;
        while addr < end {
            allocator.free(PhysAddr::new(addr));
            addr += PAGE_SIZE;
        }
    }

    crate::info!(
        "{} frames free ({} MiB)",
        allocator.free,
        allocator.free as u64 * PAGE_SIZE / 1024 / 1024
    );

    drop(allocator);

    self_test();
    crate::info!("memory self-test complete");
    crate::info!("memory initialized");
}

fn free_frame(frame: PhysAddr) {
    FRAME_ALLOCATOR.lock().free(frame);
}

fn alloc_frame() -> Option<PhysAddr> {
    FRAME_ALLOCATOR.lock().alloc()
}

fn phys_to_virt(phys: PhysAddr) -> VirtAddr {
    let hhdm_offset = HHDM_OFFSET.load(Ordering::Relaxed);
    VirtAddr::new(phys.as_u64() + hhdm_offset)
}

fn self_test() {
    let a = alloc_frame().expect("failed alloc a");
    let b = alloc_frame().expect("failed alloc b");

    assert_ne!(a, b, "same frame");
    assert!(
        a.is_aligned(PAGE_SIZE) && b.is_aligned(PAGE_SIZE),
        "unaligned frames"
    );

    free_frame(a);
    let new_a = alloc_frame().expect("failed alloc a");
    assert_eq!(a, new_a, "frame not reused");

    let a_ptr = phys_to_virt(new_a).as_mut_ptr::<u64>();
    let b_ptr = phys_to_virt(b).as_mut_ptr::<u64>();
    let slots = (PAGE_SIZE / 8) as usize;

    unsafe {
        for i in 0..slots {
            b_ptr.add(i).write(i as u64 ^ 0xA5A5_A5A5_A5A5_A5A5);
        }

        for i in 0..slots {
            a_ptr.add(i).write(i as u64 ^ 42);
        }

        for i in 0..slots {
            assert_eq!(
                b_ptr.add(i).read(),
                i as u64 ^ 0xA5A5_A5A5_A5A5_A5A5,
                "frame data mismatch"
            );
        }

        for i in 0..slots {
            assert_eq!(a_ptr.add(i).read(), i as u64 ^ 42, "frame data mismatch");
        }
    }

    free_frame(new_a);
    free_frame(b);
}
