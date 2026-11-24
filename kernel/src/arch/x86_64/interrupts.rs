use x86_64::{instructions::interrupts, structures::idt::InterruptStackFrame};

use crate::{
    arch::{apic, io},
    tasks, time,
};

pub fn enable() {
    interrupts::enable();
    crate::info!("interrupts enabled");
}

pub extern "x86-interrupt" fn spurious_handler(_frame: InterruptStackFrame) {}

pub extern "x86-interrupt" fn timer_handler(_frame: InterruptStackFrame) {
    time::tick();
    apic::local::eoi();
    tasks::schedule();
}

pub extern "x86-interrupt" fn keyboard_handler(_frame: InterruptStackFrame) {
    let scancode = io::inb(0x60);
    crate::drivers::keyboard::push_scancode(scancode);

    apic::local::eoi();
}
