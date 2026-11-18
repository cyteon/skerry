#![no_std]
#![no_main]

use core::panic::PanicInfo;

pub mod io;
pub mod syscall;

#[unsafe(naked)]
#[unsafe(no_mangle)]
extern "C" fn _start() -> ! {
    core::arch::naked_asm!(
        "and rsp, -16",
        "call {start}",
        "ud2",
        start = sym start,
    )
}

extern "C" fn start() -> ! {
    unsafe extern "Rust" {
        fn main() -> i64;
    }

    let code = unsafe { main() };
    syscall::exit(code);
}

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    syscall::exit(101);
}
