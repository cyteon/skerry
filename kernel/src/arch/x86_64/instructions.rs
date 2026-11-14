pub fn hlt() {
    unsafe {
        core::arch::asm!("hlt");
    }
}
