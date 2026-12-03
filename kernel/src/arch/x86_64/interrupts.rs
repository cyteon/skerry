use x86_64::{instructions::interrupts, structures::idt::InterruptStackFrame};

use crate::{
    arch::{apic, io},
    drivers::keyboard,
    tasks, time, tty,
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
    keyboard::push_scancode(scancode);
    tty::wake_reader();

    apic::local::eoi();
}
