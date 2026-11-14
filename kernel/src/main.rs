#![no_std]
#![no_main]
#![feature(abi_x86_interrupt)]

use core::panic::PanicInfo;

use limine::BaseRevision;

use crate::{
    arch::{gdt, idt},
    drivers::serial,
};

pub mod arch;
pub mod drivers;
pub mod utils;

#[unsafe(link_section = ".requests")]
pub static BASE_REVISION: BaseRevision = BaseRevision::new();

#[unsafe(no_mangle)]
pub extern "C" fn _start() -> ! {
    serial::init();

    if !BASE_REVISION.is_supported() {
        panic!("limine base revision not supported");
    }

    info!(
        "skerry {}, limine base revision {}",
        env!("CARGO_PKG_VERSION"),
        BASE_REVISION.actual_revision().unwrap()
    );

    gdt::init();
    idt::init();

    hlt();
}

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    serial_println!();
    serial_println!(
        "[{}KERNEL PANIC{}]",
        crate::utils::log::ERROR,
        crate::utils::log::RESET,
    );

    serial_println!("{}", _info);

    hlt();
}

pub fn hlt() -> ! {
    loop {
        arch::instructions::hlt();
    }
}
