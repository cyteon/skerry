use core::{
    alloc::Layout,
    ffi::{c_char, c_double, c_int, c_size_t, c_void},
};

use alloc::alloc::{alloc, alloc_zeroed};

#[unsafe(no_mangle)]
pub unsafe extern "C" fn malloc(size: c_size_t) -> *mut c_void {
    let layout = Layout::from_size_align(size + 16, 16).unwrap();

    unsafe {
        let base = alloc(layout);

        if base.is_null() {
            return core::ptr::null_mut();
        }

        base.cast::<usize>().write(size);
        base.add(16).cast()
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn free(ptr: *mut c_void) {
    // no freeing memory yet
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn realloc(ptr: *mut c_void, size: c_size_t) -> *mut c_void {
    unsafe {
        if ptr.is_null() {
            return malloc(size);
        }

        if size == 0 {
            free(ptr);
            return core::ptr::null_mut();
        }

        let old_size = ptr.cast::<u8>().sub(16).cast::<usize>().read();
        let new_ptr = malloc(size);

        if new_ptr.is_null() {
            return core::ptr::null_mut();
        }

        core::ptr::copy_nonoverlapping(ptr.cast::<u8>(), new_ptr.cast::<u8>(), old_size.min(size));
        free(ptr);

        new_ptr
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn calloc(nmemb: c_size_t, size: c_size_t) -> *mut c_void {
    unsafe {
        let bytes = nmemb * size;

        let layout = Layout::from_size_align(bytes + 16, 16).unwrap();
        let ptr = alloc_zeroed(layout);

        if ptr.is_null() {
            return core::ptr::null_mut();
        }

        ptr.cast::<usize>().write(bytes);
        ptr.add(16).cast()
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn exit(status: c_int) {
    libskerry::exit(status as i64);
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn abort() -> ! {
    libskerry::exit(134);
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
    j.abs()
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn system(command: *const c_char) -> c_int {
    -1
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn getenv(name: *const c_char) -> *mut c_char {
    todo!()
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn strtod(s: *const c_char, end: *mut *mut c_char) -> c_double {
    todo!()
}
