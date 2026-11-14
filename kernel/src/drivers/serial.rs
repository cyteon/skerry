// https://wiki.osdev.org/Serial_Ports
use core::fmt;

use crate::drivers::io::outb;

const COM1: u16 = 0x3F8;

pub fn init() {
    outb(COM1 + 1, 0x00);
    outb(COM1 + 3, 0x80);
    outb(COM1 + 0, 0x03);
    outb(COM1 + 1, 0x00);
    outb(COM1 + 3, 0x03);
    outb(COM1 + 2, 0xC7);
    outb(COM1 + 4, 0x0B);
}

fn writeb(byte: u8) {
    outb(COM1, byte);
}

pub struct Serial;
impl fmt::Write for Serial {
    fn write_str(&mut self, string: &str) -> fmt::Result {
        for byte in string.bytes() {
            writeb(byte);
        }

        Ok(())
    }
}

pub fn _serial_print(args: fmt::Arguments) {
    use fmt::Write;
    let _ = Serial.write_fmt(args);
}

#[macro_export]
macro_rules! serial_print {
    ($($arg:tt)*) => {
        crate::drivers::serial::_serial_print(format_args!($($arg)*));
    };
}

#[macro_export]
macro_rules! serial_println {
    () => (crate::serial_print!("\n"));
    ($($arg:tt)*) => {
        crate::serial_print!("{}\n", format_args!($($arg)*))
    };
}
