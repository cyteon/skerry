use core::ffi::{c_char, c_int};

#[unsafe(no_mangle)]
pub extern "C" fn mkdir(path: *const c_char, mode: c_int) -> c_int {
    todo!();
}
