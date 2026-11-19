#![no_std]
#![no_main]

use libskerry::*;

#[unsafe(no_mangle)]
fn main() -> i32 {
    let mut buf = [0u8; 256];

    print!("> ");

    let len = io::read(io::STDIN, &mut buf);

    let line = core::str::from_utf8(&buf[..len]).unwrap();

    println!("{}", line.trim_end());

    0
}
