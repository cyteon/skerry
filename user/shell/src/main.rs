#![no_std]
#![no_main]

extern crate alloc;

use libskerry::*;
use skerry_abi::*;

#[unsafe(no_mangle)]
fn main() {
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

        let pid = syscall::exec(name, args);

        if pid == ERR_NOT_FOUND {
            println!("shell: command not found: {}", name);
        } else if pid < 0 {
            println!("shell: unexpected error: {}", pid);
        } else {
            let exit_code = syscall::wait(pid as u64);
            print!("[{}] ", exit_code);
        }
    }
}
