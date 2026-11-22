#![no_std]
#![no_main]

extern crate alloc;

use libskerry::*;
use skerry_abi::*;

#[unsafe(no_mangle)]
fn main() -> i64 {
    loop {
        print!("skerry > ");

        let line = io::read_line();

        if line.is_empty() {
            continue;
        }

        let (name, args) = match line.split_once(' ') {
            Some((name, args)) => (name, args),
            None => (line.as_str(), ""),
        };

        let result = syscall::exec(name, args);
        if result == ERR_NOT_FOUND {
            println!("shell: command not found: {}", name);
        } else if result < 0 {
            println!("shell: unexpected error: {}", result);
        }
    }
}
