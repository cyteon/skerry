use core::ffi::{c_char, c_size_t};

#[unsafe(no_mangle)]
pub unsafe extern "C" fn strlen(s: *const c_char) -> c_size_t {
    unsafe {
        let mut n = 0;

        while *s.add(n) != 0 {
            n += 1;
        }

        n
    }
}
