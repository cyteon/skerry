#![no_std]
#![no_main]

use libskerry::*;
use skerry_abi::*;

#[unsafe(no_mangle)]
fn main() -> i64 {
    let path = libskerry::args();
    let fd = syscall::open(&path);

    if fd < 0 {
        match fd {
            ERR_INVALID => println!("ls: invalid path: {}", path),
            ERR_NOT_FOUND => println!("ls: path not found: {}", path),
            ERR_TOO_MANY_FILES => println!("ls: too many open files"),
            _ => println!("ls: unexpected error: {}", fd),
        }

        return 0;
    }

    loop {
        let mut buf = [0u8; 128];
        let len = syscall::read(fd as u64, &mut buf);

        if len <= 0 {
            break;
        }

        let str = core::str::from_utf8(&buf[..len as usize]).unwrap();
        print!("{}", str);
    }

    0
}
