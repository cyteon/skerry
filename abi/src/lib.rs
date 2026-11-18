#![no_std]

pub const EXIT: u64 = 0;
pub const WRITE: u64 = 1;

pub const ERR_NO_SYSCALL: i64 = -1;
pub const ERR_BAD_ADDR: i64 = -2;
pub const ERR_BAD_FD: i64 = -3;
