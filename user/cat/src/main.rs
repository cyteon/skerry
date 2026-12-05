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

    if filetype < 0 {
        match filetype {
            ERR_INVALID => println!("cat: invalid path: {}", path),
            ERR_NOT_FOUND => println!("cat: path not found: {}", path),
            _ => println!("cat: unexpected error: {}", filetype),
        }

        exit(1);
    } else if filetype != skerry_abi::STAT_TYPE_FILE as i64 {
        println!("cat: not a file: {}", path);
        exit(1);
    }

    let fd = syscall::open(&path, 0);

    if fd < 0 {
        match fd {
            ERR_INVALID => println!("cat: invalid path: {}", path),
            ERR_NOT_FOUND => println!("cat: path not found: {}", path),
            ERR_TOO_MANY_FILES => println!("cat: too many open files"),
            _ => println!("cat: unexpected error: {}", fd),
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
