use core::fmt;

use alloc::string::String;

use crate::syscall::exit;

pub struct Stdout;

pub const STDIN: u64 = skerry_abi::STDIN;
pub const STDOUT: u64 = skerry_abi::STDOUT;
pub const STDERR: u64 = skerry_abi::STDERR;

impl fmt::Write for Stdout {
    fn write_str(&mut self, str: &str) -> fmt::Result {
        crate::syscall::write(STDOUT, str.as_bytes());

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
    crate::syscall::read(fd, buf)
}

pub fn stat(path: &str) -> i64 {
    crate::syscall::stat(path)
}

pub fn read_line() -> String {
    let mut buf = [0u8; 256];
    let len = read(STDIN, &mut buf);

    if len < 0 {
        exit(1);
    }

    let line = core::str::from_utf8(&buf[..len as usize]).unwrap().trim();

    String::from(line)
}
