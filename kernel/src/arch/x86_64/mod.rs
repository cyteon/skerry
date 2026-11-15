pub mod gdt;
pub mod idt;
pub mod instructions;
pub mod io;
pub mod paging;

pub fn init() {
    gdt::init();
    idt::init();
}
