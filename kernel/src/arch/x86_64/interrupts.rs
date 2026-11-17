use x86_64::{instructions::interrupts, structures::idt::InterruptStackFrame};

use crate::arch::apic;

pub fn enable() {
    interrupts::enable();
    crate::info!("interrupts enabled");
}

pub extern "x86-interrupt" fn spurious_handler(_frame: InterruptStackFrame) {}
