pub mod apic;
pub mod gdt;
pub mod idt;
pub mod instructions;
pub mod interrupts;
pub mod io;
pub mod paging;
pub mod pic;
pub mod pit;
pub mod syscall;
pub mod usermode;

pub fn init() {
    gdt::init();
    idt::init();
}

pub fn init_interrupts() {
    apic::local::init();
    apic::local::init_timer();

    apic::ioapic::init();
}
