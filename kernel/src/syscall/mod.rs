pub fn dispatch(number: u64, args: [u64; 6]) -> i64 {
    match number {
        skerry_abi::WRITE => sys_write(args[0], args[1], args[2]),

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
    crate::info!("exit code {}", code);
    loop {
        x86_64::instructions::interrupts::enable_and_hlt();
    }
}

fn sys_write(fd: u64, ptr: u64, len: u64) -> i64 {
    if fd != 1 {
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

fn slice(ptr: u64, len: u64) -> Option<&'static [u8]> {
    let end = ptr.checked_add(len)?;
    Some(unsafe { core::slice::from_raw_parts(ptr as *const u8, len as usize) })
}
