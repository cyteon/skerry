#![no_std]
#![no_main]

use libskerry::*;

#[unsafe(no_mangle)]
fn main() -> i64 {
    let args = args();
    println!("{}", args);

    0
}
