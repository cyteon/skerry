use alloc::string::String;

use crate::{
    arch,
    drivers::keyboard::{self, next_char},
    tty,
};

pub fn dispatch(number: u64, args: [u64; 6]) -> i64 {
    match number {
        skerry_abi::WRITE => sys_write(args[0], args[1], args[2]),

        skerry_abi::READ => sys_read(args[0], args[1], args[2]),

        skerry_abi::EXIT => {
            sys_exit(args[0]);
        }

        _ => {
            crate::error!("unknown syscall: {}", number);
            skerry_abi::ERR_NO_SYSCALL
        }
    }
}

fn sys_exit(code: u64) -> ! {
    loop {
        arch::instructions::enable_and_hlt();
    }
}

fn sys_write(fd: u64, ptr: u64, len: u64) -> i64 {
    if fd != skerry_abi::STDOUT && fd != skerry_abi::STDERR {
        crate::error!("write: invalid fd {}", fd);
        return skerry_abi::ERR_BAD_FD;
    }

    let Some(bytes) = slice(ptr, len) else {
        crate::error!("write: invalid pointer {:x} or length {}", ptr, len);
        return skerry_abi::ERR_BAD_ADDR;
    };

    for &byte in bytes {
        crate::print!("{}", byte as char);
    }

    len as i64
}

fn sys_read(fd: u64, ptr: u64, len: u64) -> i64 {
    if fd != skerry_abi::STDIN {
        crate::error!("read: invalid fd {}", fd);
        return skerry_abi::ERR_BAD_FD;
    }

    let Some(buf) = slice_mut(ptr, len) else {
        crate::error!("read: invalid pointer {:x} or length {}", ptr, len);
        return skerry_abi::ERR_BAD_ADDR;
    };

    loop {
        while let Some(char) = keyboard::next_char() {
            if tty::input(char) {
                return tty::get_line(buf) as i64;
            }
        }

        x86_64::instructions::interrupts::enable_and_hlt();
    }
}

fn slice_mut(ptr: u64, len: u64) -> Option<&'static mut [u8]> {
    let end = ptr.checked_add(len)?;
    Some(unsafe { core::slice::from_raw_parts_mut(ptr as *mut u8, len as usize) })
}

fn slice(ptr: u64, len: u64) -> Option<&'static [u8]> {
    let end = ptr.checked_add(len)?;
    Some(unsafe { core::slice::from_raw_parts(ptr as *const u8, len as usize) })
}
