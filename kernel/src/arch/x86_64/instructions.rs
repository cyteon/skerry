pub fn hlt() {
    x86_64::instructions::hlt();
}

pub fn rdtsc() -> u64 {
    unsafe { core::arch::x86_64::_rdtsc() }
}
