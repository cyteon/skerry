#![no_std]
#![no_main]

use libskerry::println;

#[unsafe(no_mangle)]
fn main() -> i32 {
    println!("Hello, world!");

    0
}
