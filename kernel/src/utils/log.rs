pub const ERROR: &str = "\x1b[1;31m";
pub const INFO: &str = "\x1b[32m";
pub const WARN: &str = "\x1b[33m";
pub const RESET: &str = "\x1b[0m";

#[macro_export]
macro_rules! info {
    ($($arg:tt)*) => {
        crate::serial_println!(
            "{}INFO {} {}: {}",
            crate::utils::log::INFO,
            crate::utils::log::RESET,
            module_path!().strip_prefix("skerry_kernel::").unwrap_or(module_path!()),
            format_args!($($arg)*)
        )
    };
}

#[macro_export]
macro_rules! warn {
    ($($arg:tt)*) => {
        serial_println!(
            "{}WARN {} {}: {}",
            crate::utils::log::WARN,
            crate::utils::log::RESET,
            module_path!().strip_prefix("skerry_kernel::").unwrap_or(module_path!()),
            format_args!($($arg)*)
        )
    };
}

#[macro_export]
macro_rules! error {
    ($($arg:tt)*) => {
        serial_println!(
            "{}ERROR{} {}: {}",
            crate::utils::log::ERROR,
            crate::utils::log::RESET,
            module_path!().strip_prefix("skerry_kernel::").unwrap_or(module_path!()),
            format_args!($($arg)*)
        )
    };
}
