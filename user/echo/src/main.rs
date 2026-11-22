#![no_std]
#![no_main]

use libskerry::*;

#[unsafe(no_mangle)]
fn main() -> i64 {
    unsafe {
        core::arch::asm!("cli");
    }
    println!("{}", libskerry::args());

    0
}
