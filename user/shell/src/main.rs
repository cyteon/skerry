#![no_std]
#![no_main]

use libskerry::*;

#[unsafe(no_mangle)]
fn main() -> i64 {
    loop {
        print!("skerry > ");

        let mut buf = [0u8; 256];
        let len = io::read(io::STDIN, &mut buf);
        let line = core::str::from_utf8(&buf[..len]).unwrap().trim();

        let (name, args) = match line.split_once(' ') {
            Some((name, args)) => (name, args),
            None => (line, ""),
        };

        let _ = syscall::exec(name, args);
    }
}
