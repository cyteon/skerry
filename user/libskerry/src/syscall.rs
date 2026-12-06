pub fn write(fd: u64, buf: &[u8]) -> i64 {
    syscall3(skerry_abi::WRITE, fd, buf.as_ptr() as u64, buf.len() as u64)
}

pub fn read(fd: u64, buf: &mut [u8]) -> i64 {
    syscall3(
        skerry_abi::READ,
        fd,
        buf.as_mut_ptr() as u64,
        buf.len() as u64,
    )
}

pub fn stat(path: &str) -> i64 {
    let path_buf = path.as_bytes();

    syscall2(
        skerry_abi::STAT,
        path_buf.as_ptr() as u64,
        path_buf.len() as u64,
    )
}

pub fn exit(code: i64) -> ! {
    syscall1(skerry_abi::EXIT, code as u64);
    loop {}
}

pub fn exec(name: &str, args: &str) -> i64 {
    let name_buf = name.as_bytes();
    let args_buf = args.as_bytes();

    syscall4(
        skerry_abi::EXEC,
        name_buf.as_ptr() as u64,
        name_buf.len() as u64,
        args_buf.as_ptr() as u64,
        args_buf.len() as u64,
    )
}

pub fn sbrk(increment: isize) -> Option<*mut u8> {
    let ret = syscall1(skerry_abi::SBRK, increment as u64);

    if ret < 0 {
        return None;
    }

    Some(ret as *mut u8)
}

pub fn wait(pid: u64) -> i64 {
    syscall1(skerry_abi::WAIT, pid)
}

pub fn open(path: &str, flags: u64) -> i64 {
    let path_buf = path.as_bytes();

    syscall3(
        skerry_abi::OPEN,
        path_buf.as_ptr() as u64,
        path_buf.len() as u64,
        flags,
    )
}

pub fn console_mode(mode: u64) -> i64 {
    syscall1(skerry_abi::CONSOLE_MODE, mode)
}

pub fn chdir(path: &str) -> i64 {
    let path_buf = path.as_bytes();

    syscall2(
        skerry_abi::CHDIR,
        path_buf.as_ptr() as u64,
        path_buf.len() as u64,
    )
}

pub fn getcwd(buf: &mut [u8]) -> i64 {
    syscall2(
        skerry_abi::GETCWD,
        buf.as_mut_ptr() as u64,
        buf.len() as u64,
    )
}

pub fn mkdir(path: &str) -> i64 {
    let path_buf = path.as_bytes();

    syscall2(
        skerry_abi::MKDIR,
        path_buf.as_ptr() as u64,
        path_buf.len() as u64,
    )
}

pub fn lseek(fd: u64, offset: u64, whence: u64) -> i64 {
    syscall3(skerry_abi::LSEEK, fd, offset, whence)
}

pub fn uptime_ms() -> i64 {
    syscall0(skerry_abi::UPTIME_MS)
}

pub fn fb_acquire() -> i64 {
    syscall0(skerry_abi::FB_ACQUIRE)
}

pub fn fb_blit(buf: u64, width: u64, height: u64) -> i64 {
    syscall3(skerry_abi::FB_BLIT, buf, width, height)
}

pub fn key_event() -> i64 {
    syscall0(skerry_abi::KEY_EVENT)
}

fn syscall0(num: u64) -> i64 {
    let ret: i64;

    unsafe {
        core::arch::asm!(
            "int 0x80",
            inlateout("rax") num => ret,
        );
    }

    ret
}

fn syscall1(num: u64, arg1: u64) -> i64 {
    let ret: i64;

    unsafe {
        core::arch::asm!(
            "int 0x80",
            inlateout("rax") num => ret,
            in("rdi") arg1
        );
    }

    ret
}

fn syscall2(num: u64, arg1: u64, arg2: u64) -> i64 {
    let ret: i64;

    unsafe {
        core::arch::asm!(
            "int 0x80",
            inlateout("rax") num => ret,
            in("rdi") arg1,
            in("rsi") arg2
        );
    }

    ret
}

fn syscall3(num: u64, arg1: u64, arg2: u64, arg3: u64) -> i64 {
    let ret: i64;

    unsafe {
        core::arch::asm!(
            "int 0x80",
            inlateout("rax") num => ret,
            in("rdi") arg1,
            in("rsi") arg2,
            in("rdx") arg3
        );
    }

    ret
}

fn syscall4(num: u64, arg1: u64, arg2: u64, arg3: u64, arg4: u64) -> i64 {
    let ret: i64;

    unsafe {
        core::arch::asm!(
            "int 0x80",
            inlateout("rax") num => ret,
            in("rdi") arg1,
            in("rsi") arg2,
            in("rdx") arg3,
            in("r10") arg4
        );
    }

    ret
}
