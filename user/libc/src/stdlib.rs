use core::ffi::{c_char, c_double, c_int, c_size_t, c_void};

#[unsafe(no_mangle)]
pub unsafe extern "C" fn malloc(size: c_size_t) -> *mut c_void {
    todo!()
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn free(ptr: *mut c_void) {
    todo!()
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn realloc(ptr: *mut c_void, size: c_size_t) -> *mut c_void {
    todo!()
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn calloc(nmemb: c_size_t, size: c_size_t) -> *mut c_void {
    todo!()
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn exit(status: c_int) {
    todo!()
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn atoi(nptr: *const c_char) -> c_int {
    todo!()
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn atof(nptr: *const c_char) -> c_double {
    todo!()
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn abs(j: c_int) -> c_int {
    todo!()
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn system(command: *const c_char) -> c_int {
    todo!()
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn getenv(name: *const c_char) -> *mut c_char {
    todo!()
}
