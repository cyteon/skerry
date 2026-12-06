use crate::acpi;

pub mod apic;
pub mod gdt;
pub mod idt;
pub mod instructions;
pub mod interrupts;
pub mod io;
pub mod paging;
pub mod pic;
pub mod pit;
pub mod sse;
pub mod syscall;
pub mod usermode;

pub fn init() {
    gdt::init();
    idt::init();
    sse::enable();
}

pub fn init_interrupts() {
    apic::local::init();
    apic::local::init_timer();

    apic::ioapic::init();

    let (gsi, polarity, trigger) = acpi::irq_to_gsi(1);

    // keyboard
    apic::ioapic::route(gsi, 0x21, 0, polarity, trigger);
}
