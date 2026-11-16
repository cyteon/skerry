use core::sync::atomic::{AtomicU64, Ordering};
use limine::request::HhdmRequest;
use x86_64::{PhysAddr, VirtAddr, registers::control::Cr3};

use crate::arch::paging;

#[unsafe(link_section = ".requests")]
static HHDM: HhdmRequest = HhdmRequest::new();

pub mod heap;
pub mod pmm;
pub mod vmm;

static HHDM_OFFSET: AtomicU64 = AtomicU64::new(0);

pub fn init() {
    let hhdm_offset = HHDM.response().expect("no hhdm").offset;

    crate::debug!("hhdm offset: {:#x}", hhdm_offset);
    HHDM_OFFSET.store(hhdm_offset, Ordering::Relaxed);

    pmm::init();
    vmm::init();
    heap::init();

    self_test();
}

pub fn phys_to_virt(phys: PhysAddr) -> VirtAddr {
    let hhdm_offset = HHDM_OFFSET.load(Ordering::Relaxed);
    VirtAddr::new(phys.as_u64() + hhdm_offset)
}

fn self_test() {
    let frame = pmm::alloc_frame().unwrap();

    assert_eq!(paging::translate(phys_to_virt(frame)), Some(frame));
    assert_eq!(paging::translate(VirtAddr::new(0xdeadbeef)), None);

    let root = Cr3::read().0.start_address();
    let virt = VirtAddr::new(0xffff_9000_0000_0000);

    assert_eq!(paging::translate(virt), None);
    paging::map_page(root, virt, frame, paging::WRITABLE | paging::NO_EXECUTE).unwrap();
    assert_eq!(paging::translate(virt), Some(frame));

    unsafe {
        virt.as_mut_ptr::<u64>().write(0xdeadbeef);
        assert_eq!(phys_to_virt(frame).as_ptr::<u64>().read(), 0xdeadbeef);
    }

    assert!(matches!(
        paging::map_page(root, virt, frame, paging::WRITABLE | paging::NO_EXECUTE),
        Err(paging::MapError::AlreadyMapped)
    ));

    crate::info!("memory self-test complete");
    crate::info!("memory initialized");
}
