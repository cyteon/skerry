use core::ffi::{CStr, c_char, c_int};

use libskerry::io;

#[unsafe(no_mangle)]
pub extern "C" fn mkdir(path: *const c_char, mode: c_int) -> c_int {
    let path = unsafe { CStr::from_ptr(path).to_str().unwrap() };
    io::mkdir(path) as c_int
}
