#![no_std]
#![no_main]
#![feature(abi_x86_interrupt)]

extern crate alloc;

use core::panic::PanicInfo;
use limine::BaseRevision;

use crate::{
    arch::{gdt, usermode},
    drivers::{framebuffer, keyboard, serial},
    elf::USER_STACK_TOP,
    memory::vmm,
};

pub mod acpi;
pub mod arch;
pub mod drivers;
pub mod lib;
pub mod memory;
pub mod syscall;

pub mod console;
pub mod elf;
pub mod time;
pub mod tty;

#[unsafe(link_section = ".requests")]
static BASE_REVISION: BaseRevision = BaseRevision::new();

#[unsafe(no_mangle)]
pub extern "C" fn _start() -> ! {
    time::mark_boot();
    serial::init();
    time::init_early();

    framebuffer::init();
    console::init();

    if !BASE_REVISION.is_supported() {
        panic!("limine base revision not supported");
    }

    info!(
        "skerry {}, limine base revision {}",
        env!("CARGO_PKG_VERSION"),
        BASE_REVISION.actual_revision().unwrap()
    );

    arch::init();
    memory::init();
    acpi::init();

    arch::init_interrupts();
    arch::interrupts::enable();

    let kernel_stack = vmm::alloc_kernel_stack(16);
    gdt::set_kernel_stack(kernel_stack);

    crate::info!("boot finished in {} ms, starting shell", time::now_ms());

    let root = vmm::kernel_root();

    let shell = elf::load_module("/boot/shell").unwrap();
    let entry = elf::load(shell, root).expect("failed to load shell");

    usermode::enter(entry.as_u64(), USER_STACK_TOP);

    hlt();
}

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    println!();
    println!(
        "[{}KERNEL PANIC{}]",
        crate::lib::log::ERROR,
        crate::lib::log::RESET,
    );

    println!("{}", _info);

    hlt();
}

pub fn hlt() -> ! {
    loop {
        arch::instructions::hlt();
    }
}
