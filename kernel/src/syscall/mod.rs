use alloc::format;

use crate::{fs, lib::fds, process};

pub fn dispatch(number: u64, args: [u64; 6]) -> i64 {
    match number {
        skerry_abi::WRITE => sys_write(args[0], args[1], args[2]),
        skerry_abi::READ => fds::read(args[0] as usize, args[1] as *mut u8, args[2] as usize)
            .unwrap_or(skerry_abi::ERR_BAD_FD as usize) as i64,
        skerry_abi::EXEC => sys_exec(args[0], args[1], args[2], args[3]),
        skerry_abi::SBRK => process::sbrk(args[0]),
        skerry_abi::OPEN => sys_open(args[0], args[1]),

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
    if code == 101 {
        crate::error!("program panicked");
    } else if code != 0 {
        crate::error!("program exited with code {}", code);
    }

    process::launch_shell();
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

fn sys_exec(name_ptr: u64, name_len: u64, arg_ptr: u64, arg_len: u64) -> i64 {
    let Some(name_bytes) = slice(name_ptr, name_len) else {
        crate::error!(
            "exec: invalid name pointer {:x} or length {}",
            name_ptr,
            name_len
        );
        return skerry_abi::ERR_BAD_ADDR;
    };
    let name = core::str::from_utf8(name_bytes).unwrap();

    let Some(arg_bytes) = slice(arg_ptr, arg_len) else {
        crate::error!(
            "exec: invalid arg pointer {:x} or length {}",
            arg_ptr,
            arg_len
        );
        return skerry_abi::ERR_BAD_ADDR;
    };

    let mut args_buf = [0u8; 256];
    args_buf[..arg_bytes.len()].copy_from_slice(arg_bytes);
    let args = &args_buf[..arg_bytes.len()];

    let fs = fs::FS.lock();
    let ino = match fs.lookup(name) {
        Ok(ino) => ino,
        Err(_) => {
            let Ok(ino) = fs.lookup(&format!("/bin/{}", name)) else {
                crate::error!("exec: file not found: {}", name);
                return skerry_abi::ERR;
            };
            ino
        }
    };

    process::launch(fs, ino, args);
}

fn sys_open(path_ptr: u64, path_len: u64) -> i64 {
    let Some(path_bytes) = slice(path_ptr, path_len) else {
        crate::error!(
            "open: invalid path pointer {:x} or length {}",
            path_ptr,
            path_len
        );
        return skerry_abi::ERR_BAD_ADDR;
    };

    let path = core::str::from_utf8(path_bytes).unwrap();

    match fds::open(path) {
        Some(fd) => fd as i64,
        None => {
            crate::error!("open: file not found: {}", path);
            skerry_abi::ERR
        }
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
