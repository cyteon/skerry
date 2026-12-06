#![no_std]

// syscalls
pub const EXIT: u64 = 0;
pub const WRITE: u64 = 1;
pub const READ: u64 = 2;
pub const EXEC: u64 = 3;
pub const SBRK: u64 = 4;
pub const OPEN: u64 = 5;
pub const STAT: u64 = 6;
pub const WAIT: u64 = 7;
pub const CONSOLE_MODE: u64 = 8;
pub const CHDIR: u64 = 9;
pub const GETCWD: u64 = 10;
pub const MKDIR: u64 = 11;
pub const LSEEK: u64 = 12;
pub const UPTIME_MS: u64 = 13;
pub const FB_ACQUIRE: u64 = 14;
pub const FB_BLIT: u64 = 15;
pub const KEY_EVENT: u64 = 16;

// errors
pub const ERR: i64 = -1;
pub const ERR_NO_SYSCALL: i64 = -2;
pub const ERR_BAD_ADDR: i64 = -3;
pub const ERR_BAD_FD: i64 = -4;
pub const ERR_NO_MEM: i64 = -5;
pub const ERR_INVALID: i64 = -6;
pub const ERR_NOT_FOUND: i64 = -7;
pub const ERR_TOO_MANY_FILES: i64 = -8;
pub const ERR_NOT_DIR: i64 = -9;
pub const ERR_EXISTS: i64 = -10;
pub const ERR_BUSY: i64 = -11;

// fds
pub const STDIN: u64 = 0;
pub const STDOUT: u64 = 1;
pub const STDERR: u64 = 2;

// other
pub const STAT_TYPE_FILE: u64 = 0;
pub const STAT_TYPE_DIR: u64 = 1;

pub const CONSOLE_COOKED: u64 = 0;
pub const CONSOLE_RAW: u64 = 1;

pub const OPEN_CREATE: u64 = 1;
pub const OPEN_TRUNCATE: u64 = 2;
pub const OPEN_APPEND: u64 = 3;

pub const SEEK_SET: u64 = 0;
pub const SEEK_CUR: u64 = 1;
pub const SEEK_END: u64 = 2;

pub const KEY_PRESSED: i64 = 1 << 16;
pub const KEY_UP: u64 = 0x100;
pub const KEY_DOWN: u64 = 0x101;
pub const KEY_LEFT: u64 = 0x102;
pub const KEY_RIGHT: u64 = 0x103;
pub const KEY_BACKSPACE: u64 = 0x104;
pub const KEY_ENTER: u64 = 0x105;
pub const KEY_SPACE: u64 = 0x106;
pub const KEY_CTRL: u64 = 0x107;
pub const KEY_SHIFT: u64 = 0x108;
pub const KEY_ALT: u64 = 0x109;
pub const KEY_TAB: u64 = 0x10A;
pub const KEY_ESC: u64 = 0x10B;
