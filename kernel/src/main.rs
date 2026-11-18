#![no_std]
#![no_main]
#![feature(abi_x86_interrupt)]

extern crate alloc;

use core::panic::PanicInfo;
use limine::BaseRevision;
use x86_64::VirtAddr;

use crate::{
    arch::gdt,
    drivers::{framebuffer, serial},
    memory::{phys_to_virt, vmm},
};

pub mod acpi;
pub mod arch;
pub mod drivers;
pub mod lib;
pub mod memory;
pub mod syscall;

pub mod console;
pub mod time;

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

    usermode_test();

    hlt();
}

const TEST_PROGRAM: &[u8] = include_bytes!("../../user/test");

fn usermode_test() {
    const USER_CODE: u64 = 0x40_0000;
    const USER_STACK: u64 = 0x80_0000;

    let root = vmm::kernel_root();

    let code = memory::pmm::alloc_frame_zeroed().unwrap();
    let ptr = phys_to_virt(code).as_mut_ptr::<u8>();

    unsafe {
        core::ptr::copy_nonoverlapping(TEST_PROGRAM.as_ptr(), ptr, TEST_PROGRAM.len());
    }

    arch::paging::map_page(
        root,
        VirtAddr::new(USER_CODE),
        code,
        arch::paging::WRITABLE | arch::paging::USER_ACCESSIBLE,
    )
    .unwrap();

    let stack = memory::pmm::alloc_frame_zeroed().unwrap();
    arch::paging::map_page(
        root,
        VirtAddr::new(USER_STACK),
        stack,
        arch::paging::WRITABLE | arch::paging::USER_ACCESSIBLE | arch::paging::NO_EXECUTE,
    )
    .unwrap();

    crate::arch::usermode::enter(USER_CODE, USER_STACK);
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
