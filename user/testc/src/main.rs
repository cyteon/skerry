#![no_std]
#![no_main]

use libskerry::*;
use skerry_libc as _;

unsafe extern "C" {
    fn c_main(argc: i32, argv: *const *const u8) -> i32;
}

#[unsafe(no_mangle)]
fn main() {
    let code = unsafe { c_main(0, core::ptr::null()) };
    syscall::exit(code as i64);
}
