#![no_std]
#![no_main]

extern crate alloc;
use alloc::{string::String, vec::Vec};

use libskerry::*;
use skerry_abi::*;

enum Key {
    Char(char),
    Enter,
    Backspace,
    Up,
    Down,
    Other,
}

#[unsafe(no_mangle)]
fn main() {
    io::chdir("/home");
    let mut history: Vec<String> = Vec::new();

    loop {
        let cwd = io::getcwd();
        print!("skerry {} > ", cwd);

        io::console_mode(skerry_abi::CONSOLE_RAW);
        let line = read_line(&history);
        io::console_mode(skerry_abi::CONSOLE_COOKED);

        if line.is_empty() {
            continue;
        }

        history.push(line.clone());

        let (name, args) = match line.split_once(' ') {
            Some((name, args)) => (name, args),
            None => (line.as_str(), ""),
        };

        if name == "cd" {
            let err = io::chdir(args);

            if err < 0 {
                match err {
                    ERR_INVALID => println!("shell: invalid path: {}", args),
                    ERR_NOT_FOUND => println!("shell: path not found: {}", args),
                    _ => println!("shell: unexpected error: {}", err),
                }
            }

            continue;
        }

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

fn read_line(history: &Vec<String>) -> String {
    let mut line = String::new();
    let mut index = history.len();

    loop {
        match read_key() {
            Key::Char(c) => {
                line.push(c);
                print!("{}", c);
            }

            Key::Enter => {
                println!();
                return line;
            }

            Key::Backspace => {
                if !line.is_empty() {
                    line.pop();
                    print!("\x08 \x08");
                }
            }

            Key::Up => {
                if index > 0 {
                    for _ in 0..line.len() {
                        print!("\x08 \x08");
                    }

                    index -= 1;
                    line = history[index].clone();

                    print!("{}", line);
                }
            }

            Key::Down => {
                if index < history.len() - 1 {
                    for _ in 0..line.len() {
                        print!("\x08 \x08");
                    }

                    index += 1;
                    line = history[index].clone();

                    print!("{}", line);
                } else if index == history.len() - 1 {
                    for _ in 0..line.len() {
                        print!("\x08 \x08");
                    }

                    index += 1;
                    line.clear();
                }
            }

            _ => {}
        }
    }
}

fn read_key() -> Key {
    let mut buf = [0u8; 4];
    let n = io::read(skerry_abi::STDIN, &mut buf) as usize;

    match &buf[..n] {
        b"\n" => Key::Enter,
        b"\x08" => Key::Backspace,
        b"\x1b[A" => Key::Up,
        b"\x1b[B" => Key::Down,
        [c] => Key::Char(*c as char),
        _ => Key::Other,
    }
}
