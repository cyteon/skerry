pub const ERROR: &str = "\x1b[1;31m";
pub const INFO: &str = "\x1b[32m";
pub const WARN: &str = "\x1b[33m";
pub const DEBUG: &str = "\x1b[2m";
pub const RESET: &str = "\x1b[0m";

#[macro_export]
macro_rules! info {
    ($($arg:tt)*) => {
        crate::serial_println!(
            "{}INFO {} {}: {}",
            crate::lib::log::INFO,
            crate::lib::log::RESET,
            module_path!().strip_prefix("skerry_kernel::").unwrap_or(module_path!()),
            format_args!($($arg)*)
        )
    };
}

#[macro_export]
macro_rules! debug {
    ($($arg:tt)*) => {
        crate::serial_println!(
            "{}DEBUG{} {}: {}",
            crate::lib::log::DEBUG,
            crate::lib::log::RESET,
            module_path!().strip_prefix("skerry_kernel::").unwrap_or(module_path!()),
            format_args!($($arg)*)
        )
    };
}

#[macro_export]
macro_rules! warn {
    ($($arg:tt)*) => {
        crate::serial_println!(
            "{}WARN {} {}: {}",
            crate::lib::log::WARN,
            crate::lib::log::RESET,
            module_path!().strip_prefix("skerry_kernel::").unwrap_or(module_path!()),
            format_args!($($arg)*)
        )
    };
}

#[macro_export]
macro_rules! error {
    ($($arg:tt)*) => {
        crate::serial_println!(
            "{}ERROR{} {}: {}",
            crate::lib::log::ERROR,
            crate::lib::log::RESET,
            module_path!().strip_prefix("skerry_kernel::").unwrap_or(module_path!()),
            format_args!($($arg)*)
        )
    };
}
