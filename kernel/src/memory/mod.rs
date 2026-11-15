use core::sync::atomic::{AtomicU64, Ordering};
use limine::request::HhdmRequest;
use x86_64::{PhysAddr, VirtAddr};

use crate::arch::paging;

#[unsafe(link_section = ".requests")]
static HHDM: HhdmRequest = HhdmRequest::new();

pub mod pmm;

static HHDM_OFFSET: AtomicU64 = AtomicU64::new(0);

pub fn init() {
    let hhdm_offset = HHDM.response().expect("no hhdm").offset;

    crate::debug!("hhdm offset: {:#x}", hhdm_offset);
    HHDM_OFFSET.store(hhdm_offset, Ordering::Relaxed);

    pmm::init();

    let frame = pmm::alloc_frame().unwrap();
    assert_eq!(paging::translate(phys_to_virt(frame)), Some(frame));
    pmm::free_frame(frame);

    assert_eq!(paging::translate(VirtAddr::new(0xdeadbeef)), None);
}

pub fn phys_to_virt(phys: PhysAddr) -> VirtAddr {
    let hhdm_offset = HHDM_OFFSET.load(Ordering::Relaxed);
    VirtAddr::new(phys.as_u64() + hhdm_offset)
}
