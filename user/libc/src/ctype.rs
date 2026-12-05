use core::ffi::c_int;

#[unsafe(no_mangle)]
pub extern "C" fn toupper(c: c_int) -> c_int {
    todo!();
}

#[unsafe(no_mangle)]
pub extern "C" fn isspace(c: c_int) -> c_int {
    todo!();
}
