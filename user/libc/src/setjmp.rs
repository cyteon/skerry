use core::ffi::{c_int, c_long};

type jmp_buf = [c_long; 8];

#[unsafe(no_mangle)]
pub extern "C" fn setjmp(env: *mut jmp_buf) -> c_int {
    todo!()
}

#[unsafe(no_mangle)]
pub extern "C" fn longjmp(env: *mut jmp_buf, val: c_int) -> ! {
    todo!()
}
