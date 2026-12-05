use crate::string;
use core::ffi::{c_char, c_int};

#[unsafe(no_mangle)]
pub unsafe extern "C" fn puts(s: *const c_char) -> c_int {
    unsafe {
        let len = string::strlen(s);

        let slice = core::slice::from_raw_parts(s as *const u8, len);
        let s = core::str::from_utf8(slice).unwrap();

        libskerry::println!("{}", s);
    }

    0
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn putchar(c: c_int) -> c_int {
    libskerry::print!("{}", c as u8 as char);

    0
}
