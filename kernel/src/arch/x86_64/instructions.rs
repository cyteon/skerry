pub fn hlt() {
    x86_64::instructions::hlt();
}

pub fn rdtsc() -> u64 {
    unsafe { core::arch::x86_64::_rdtsc() }
}

pub fn enable_and_hlt() {
    x86_64::instructions::interrupts::enable_and_hlt();
}

pub fn without_interrupts<F, R>(f: F) -> R
where
    F: FnOnce() -> R,
{
    x86_64::instructions::interrupts::without_interrupts(f)
}
