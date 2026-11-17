use core::sync::atomic::{AtomicU64, Ordering};

use crate::arch::{instructions::rdtsc, pit};

static TICKS: AtomicU64 = AtomicU64::new(0);

static BOOT_TSC: AtomicU64 = AtomicU64::new(0);
static TSC_PER_MS: AtomicU64 = AtomicU64::new(0);

pub fn mark_boot() {
    let tsc = rdtsc();
    BOOT_TSC.store(tsc, Ordering::Relaxed);
}

pub fn init_early() {
    let start = rdtsc();
    pit::wait_ms(10);
    let end = rdtsc();

    let per_ms = (end - start) / 10;
    TSC_PER_MS.store(per_ms, Ordering::Relaxed);

    crate::info!("tsc calibrated to {} ticks/ms", per_ms);
}

pub fn tick() {
    TICKS.fetch_add(1, Ordering::Relaxed);
}

pub fn now_ms() -> u64 {
    let per_ms = TSC_PER_MS.load(Ordering::Relaxed);
    let boot_tsc = BOOT_TSC.load(Ordering::Relaxed);
    let tsc = rdtsc();

    let elapsed = tsc - boot_tsc;

    elapsed / per_ms
}

pub fn ticks() -> u64 {
    TICKS.load(Ordering::Relaxed)
}
