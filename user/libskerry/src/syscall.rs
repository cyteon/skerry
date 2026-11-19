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

pub fn write(fd: u64, buf: &[u8]) -> i64 {
    syscall3(skerry_abi::WRITE, fd, buf.as_ptr() as u64, buf.len() as u64)
}

pub fn read(fd: u64, buf: &mut [u8]) -> usize {
    let ret = syscall3(
        skerry_abi::READ,
        fd,
        buf.as_mut_ptr() as u64,
        buf.len() as u64,
    );

    if ret < 0 {
        return 0;
    }

    ret as usize
}

pub fn exit(code: i64) -> ! {
    syscall3(skerry_abi::EXIT, code as u64, 0, 0);
    loop {}
}
