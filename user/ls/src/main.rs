#![no_std]
#![no_main]

use libskerry::*;
use skerry_abi::*;

#[unsafe(no_mangle)]
fn main() {
    let path = libskerry::args();
    let filetype = io::stat(&path);

    if filetype < 0 {
        match filetype {
            ERR_INVALID => println!("ls: invalid path: {}", path),
            ERR_NOT_FOUND => println!("ls: path not found: {}", path),
            _ => println!("ls: unexpected error: {}", filetype),
        }

        exit(1);
    } else if filetype != skerry_abi::STAT_TYPE_DIR as i64 {
        println!("ls: not a directory: {}", path);
        exit(1);
    }

    let fd = syscall::open(&path, 0);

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

        let str = core::str::from_utf8(&buf[..len as usize]).unwrap();
        print!("{}", str);
    }
}
