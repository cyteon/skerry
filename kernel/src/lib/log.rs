use core::fmt::Arguments;

use crate::time;

pub const ERROR: &str = "\x1b[1;31m";
pub const INFO: &str = "\x1b[32m";
pub const WARN: &str = "\x1b[33m";
pub const DEBUG: &str = "\x1b[90m";
pub const MUTED: &str = "\x1b[90m";
pub const RESET: &str = "\x1b[0m";

pub enum LogLevel {
    Error,
    Info,
    Warn,
    Debug,
}

pub fn log(level: LogLevel, message: Arguments, module_path: &str) {
    let level_str = match level {
        LogLevel::Error => "ERROR",
        LogLevel::Info => "INFO ",
        LogLevel::Warn => "WARN ",
        LogLevel::Debug => "DEBUG",
    };

    let level_color = match level {
        LogLevel::Error => ERROR,
        LogLevel::Info => INFO,
        LogLevel::Warn => WARN,
        LogLevel::Debug => DEBUG,
    };

    let ms = time::now_ms();

    crate::serial_println!(
        "{}[{:>5}.{:03}]{} {}{}{} {}: {}",
        MUTED,
        ms / 1000,
        ms % 1000,
        RESET,
        level_color,
        level_str,
        RESET,
        module_path
            .strip_prefix("skerry_kernel::")
            .unwrap_or(module_path),
        message
    );
}

#[macro_export]
macro_rules! info {
    ($($arg:tt)*) => {
        crate::lib::log::log(crate::lib::log::LogLevel::Info, format_args!($($arg)*), module_path!());
    };
}

#[macro_export]
macro_rules! debug {
    ($($arg:tt)*) => {
        crate::lib::log::log(crate::lib::log::LogLevel::Debug, format_args!($($arg)*), module_path!());
    };
}

#[macro_export]
macro_rules! warn {
    ($($arg:tt)*) => {
        crate::lib::log::log(crate::lib::log::LogLevel::Warn, format_args!($($arg)*), module_path!());
    };
}

#[macro_export]
macro_rules! error {
    ($($arg:tt)*) => {
        crate::lib::log::log(crate::lib::log::LogLevel::Error, format_args!($($arg)*), module_path!());
    };
}
