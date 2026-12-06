use core::fmt;

use alloc::string::String;

use crate::syscall;

pub struct Stdout;

pub const STDIN: u64 = skerry_abi::STDIN;
pub const STDOUT: u64 = skerry_abi::STDOUT;
pub const STDERR: u64 = skerry_abi::STDERR;

impl fmt::Write for Stdout {
    fn write_str(&mut self, str: &str) -> fmt::Result {
        syscall::write(STDOUT, str.as_bytes());

        Ok(())
    }
}

#[macro_export]
macro_rules! print {
    ($($arg:tt)*) => {{
        use core::fmt::Write;
        let _ = write!($crate::io::Stdout, $($arg)*);
    }};
}

#[macro_export]
macro_rules! println {
    () => ($crate::print!("\n"));
    ($($arg:tt)*) => {{
        $crate::print!("{}\n", format_args!($($arg)*));
    }};
}

pub fn read(fd: u64, buf: &mut [u8]) -> i64 {
    syscall::read(fd, buf)
}

pub fn stat(path: &str) -> i64 {
    syscall::stat(path)
}

pub fn read_line() -> String {
    let mut buf = [0u8; 256];
    let len = read(STDIN, &mut buf);

    if len < 0 {
        syscall::exit(1);
    }

    let line = core::str::from_utf8(&buf[..len as usize]).unwrap().trim();

    String::from(line)
}

pub fn console_mode(mode: u64) {
    syscall::console_mode(mode);
}

pub fn chdir(path: &str) -> i64 {
    syscall::chdir(path)
}

pub fn getcwd() -> String {
    let mut buf = [0u8; 256];
    let len = syscall::getcwd(&mut buf);

    if len < 0 {
        syscall::exit(1);
    }

    let cwd = core::str::from_utf8(&buf[..len as usize]).unwrap();
    String::from(cwd)
}

pub fn mkdir(path: &str) -> i64 {
    syscall::mkdir(path)
}

pub fn lseek(fd: u64, offset: u64, whence: u64) -> i64 {
    syscall::lseek(fd, offset, whence)
}
