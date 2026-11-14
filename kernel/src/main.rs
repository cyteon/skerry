#![no_std]
#![no_main]

use core::panic::PanicInfo;

pub mod arch;

#[unsafe(no_mangle)]
pub extern "C" fn _start() -> ! {
    loop {
        arch::hlt();
    }
}

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    loop {
        arch::hlt();
    }
}
