#![no_std]
#![no_main]

use libskerry::{syscall::exit, *};

#[unsafe(no_mangle)]
fn main() -> i64 {
    let path = libskerry::args();
    let fd = syscall::open(&path);

    if fd < 0 {
        println!("failed to folder {}: error code {}", path, fd);
        exit(1)
    }

    loop {
        let mut buf = [0u8; 128];
        let len = syscall::read(fd as u64, &mut buf);

        if len == 0 {
            break;
        }

        let str = core::str::from_utf8(&buf[..len as usize]).unwrap();
        print!("{}", str);
    }

    0
}
