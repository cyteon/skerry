use core::ffi::c_int;

#[unsafe(no_mangle)]
pub extern "C" fn toupper(c: c_int) -> c_int {
    let char = c as u8 as char;

    if char.is_ascii_lowercase() {
        return char.to_ascii_uppercase() as c_int;
    }

    c
}

#[unsafe(no_mangle)]
pub extern "C" fn isspace(c: c_int) -> c_int {
    let char = c as u8 as char;

    if char.is_ascii_whitespace() {
        return 1;
    }

    0
}

#[unsafe(no_mangle)]
pub extern "C" fn isdigit(c: c_int) -> c_int {
    todo!();
}

#[unsafe(no_mangle)]
pub extern "C" fn isalnum(c: c_int) -> c_int {
    todo!();
}
