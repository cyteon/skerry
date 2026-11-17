use core::sync::atomic::{AtomicU64, Ordering};

use crate::{
    acpi,
    arch::{paging, pic, pit},
    memory::{phys_to_virt, vmm},
};

static LAPIC_BASE: AtomicU64 = AtomicU64::new(0);

const LAPIC_ID: u64 = 0x20;
const LAPIC_VERSION: u64 = 0x30;
const TPR: u64 = 0x80;
const EOI: u64 = 0xB0;

const LVT_TIMER: u64 = 0x320;
const TIMER_INITIAL: u64 = 0x380;
const TIMER_CURRENT: u64 = 0x390;
const TIMER_DIVIDE: u64 = 0x3E0;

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

// ticks per ms
fn calibrate_timer() -> u32 {
    write_reg(TIMER_DIVIDE, 0b0011);
    write_reg(LVT_TIMER, 1 << 16);
    write_reg(TIMER_INITIAL, u32::MAX);

    pit::wait_ms(10);

    let elapsed = u32::MAX - read_reg(TIMER_CURRENT);
    write_reg(TIMER_INITIAL, 0);

    elapsed / 10
}

const TICK_MS: u32 = 1;
pub fn init_timer() {
    let ticks_per_ms = calibrate_timer();
    crate::debug!("lapic timer calibrated to {} ticks/ms", ticks_per_ms);

    write_reg(TIMER_DIVIDE, 0b0011);
    write_reg(LVT_TIMER, 0x20 | (1 << 17));
    write_reg(TIMER_INITIAL, ticks_per_ms * TICK_MS);

    crate::info!("lapic timer initialized");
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
