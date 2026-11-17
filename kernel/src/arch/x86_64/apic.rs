use core::sync::atomic::{AtomicU64, Ordering};

use crate::{
    acpi,
    arch::{paging, pic},
    memory::{phys_to_virt, vmm},
};

static LAPIC_BASE: AtomicU64 = AtomicU64::new(0);

const LAPIC_ID: u64 = 0x20;
const LAPIC_VERSION: u64 = 0x30;
const TPR: u64 = 0x80;
const EOI: u64 = 0xB0;

pub fn init() {
    let acpi = acpi::info();

    if acpi.legacy_pics_installed {
        pic::disable();
    }

    let virt = phys_to_virt(acpi.local_apic_addr);
    paging::map_page(
        vmm::kernel_root(),
        virt,
        acpi.local_apic_addr,
        paging::WRITABLE | paging::NO_EXECUTE | paging::NO_CACHE,
    )
    .expect("failed to map lapic");
    LAPIC_BASE.store(virt.as_u64(), Ordering::Relaxed);

    // enable lapic
    write_reg(0xF0, 0xFF | 0x100);

    // all interrupts
    write_reg(TPR, 0);

    let id = read_reg(LAPIC_ID) >> 24;
    let version = read_reg(LAPIC_VERSION);

    crate::info!(
        "lapic initialized at {:#x}, id {}, version {}",
        virt,
        id,
        version & 0xFF
    );
}

fn read_reg(offset: u64) -> u32 {
    let base = LAPIC_BASE.load(Ordering::Relaxed);
    let ptr = (base + offset) as *const u32;

    unsafe { ptr.read_volatile() }
}

fn write_reg(offset: u64, value: u32) {
    let base = LAPIC_BASE.load(Ordering::Relaxed);
    let ptr = (base + offset) as *mut u32;

    unsafe { ptr.write_volatile(value) };
}

pub fn eoi() {
    write_reg(EOI, 0);
}
