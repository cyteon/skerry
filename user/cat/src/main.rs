#![no_std]
#![no_main]

extern crate alloc;

use alloc::string::String;
use libskerry::*;
use skerry_abi::*;

#[unsafe(no_mangle)]
fn main() {
    let path = libskerry::args();
    let filetype = io::stat(&path);

    if filetype != skerry_abi::STAT_TYPE_FILE as i64 {
        println!("ls: not a file: {}", path);
        exit(1);
    }

    let fd = syscall::open(&path);

    if fd < 0 {
        match fd {
            ERR_INVALID => println!("ls: invalid path: {}", path),
            ERR_NOT_FOUND => println!("ls: path not found: {}", path),
            ERR_TOO_MANY_FILES => println!("ls: too many open files"),
            _ => println!("ls: unexpected error: {}", fd),
        }

        exit(1);
    }

    loop {
        let mut buf = [0u8; 128];
        let len = syscall::read(fd as u64, &mut buf);

        if len <= 0 {
            break;
        }

        let str = String::from_utf8_lossy(&buf[..len as usize]);
        print!("{}", str);
    }
}
