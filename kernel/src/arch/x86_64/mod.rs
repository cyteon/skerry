pub mod apic;
pub mod gdt;
pub mod idt;
pub mod instructions;
pub mod interrupts;
pub mod io;
pub mod paging;
pub mod pic;

pub fn init() {
    gdt::init();
    idt::init();
}

pub fn init_interrupts() {
    apic::init();
}
