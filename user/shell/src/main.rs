#![no_std]
#![no_main]

extern crate alloc;

use libskerry::*;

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

        let _ = syscall::exec(name, args);
    }
}
