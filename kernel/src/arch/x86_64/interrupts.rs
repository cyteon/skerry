use x86_64::{instructions::interrupts, structures::idt::InterruptStackFrame};

use crate::{arch::apic, time};

pub fn enable() {
    interrupts::enable();
    crate::info!("interrupts enabled");
}

pub extern "x86-interrupt" fn spurious_handler(_frame: InterruptStackFrame) {}

pub extern "x86-interrupt" fn timer_handler(_frame: InterruptStackFrame) {
    time::tick();
    apic::local::eoi();
}
