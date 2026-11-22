#![no_std]
#![no_main]

use libskerry::*;

#[unsafe(no_mangle)]
fn main() {
    println!("{}", libskerry::args());
}
