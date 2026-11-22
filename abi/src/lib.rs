#![no_std]

pub const EXIT: u64 = 0;
pub const WRITE: u64 = 1;
pub const READ: u64 = 2;
pub const EXEC: u64 = 3;
pub const SBRK: u64 = 4;
pub const OPEN: u64 = 5;

pub const ERR: i64 = -1;
pub const ERR_NO_SYSCALL: i64 = -2;
pub const ERR_BAD_ADDR: i64 = -3;
pub const ERR_BAD_FD: i64 = -4;
pub const ERR_NO_MEM: i64 = -5;
pub const ERR_INVALID: i64 = -6;
pub const ERR_NOT_FOUND: i64 = -7;
pub const ERR_TOO_MANY_FILES: i64 = -8;

pub const STDIN: u64 = 0;
pub const STDOUT: u64 = 1;
pub const STDERR: u64 = 2;
