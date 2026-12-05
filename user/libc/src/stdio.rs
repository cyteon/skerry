use crate::string;
use core::ffi::{VaList, c_char, c_int, c_long, c_size_t, c_void};

#[unsafe(no_mangle)]
pub static mut errno: c_int = 0;

#[unsafe(no_mangle)]
pub static stdout: c_int = 1;

#[unsafe(no_mangle)]
pub static stderr: c_int = 2;

#[repr(C)]
pub struct FILE {}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn fprintf(file: *mut FILE, format: *const c_char, mut args: ...) -> c_int {
    todo!();
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn vfprintf(file: *mut FILE, format: *const c_char, args: VaList) -> c_int {
    todo!();
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn sscanf(s: *const c_char, format: *const c_char, mut args: ...) -> c_int {
    todo!();
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn fopen(path: *const c_char, mode: *const c_char) -> *mut FILE {
    todo!();
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn fclose(file: *mut FILE) -> c_int {
    todo!();
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn fread(
    ptr: *mut c_void,
    size: c_size_t,
    n: c_size_t,
    file: *mut FILE,
) -> c_size_t {
    todo!();
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn fwrite(
    ptr: *const c_void,
    size: c_size_t,
    n: c_size_t,
    file: *mut FILE,
) -> c_size_t {
    todo!();
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn fseek(file: *mut FILE, offset: c_long, whence: c_int) -> c_int {
    todo!();
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn ftell(file: *mut FILE) -> c_long {
    todo!();
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn fflush(file: *mut FILE) -> c_int {
    todo!();
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn remove(path: *const c_char) -> c_int {
    todo!();
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn rename(old_path: *const c_char, new_path: *const c_char) -> c_int {
    todo!();
}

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

#[unsafe(no_mangle)]
pub unsafe extern "C" fn _putchar(c: c_char) {
    libskerry::print!("{}", c as u8 as char);
}
