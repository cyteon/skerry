use core::ffi::{c_char, c_int, c_size_t};

fn lower(c: u8) -> u8 {
    if c.is_ascii_uppercase() {
        c.to_ascii_lowercase()
    } else {
        c
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn strcasecmp(s1: *const c_char, s2: *const c_char) -> c_int {
    unsafe {
        let mut i = 0;

        loop {
            let s1 = lower(*s1.add(i) as u8);
            let s2 = lower(*s2.add(i) as u8);

            if s1 != s2 || s1 == 0 {
                return s1 as c_int - s2 as c_int;
            }

            i += 1;
        }
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn strncasecmp(s1: *const c_char, s2: *const c_char, n: c_size_t) -> c_int {
    unsafe {
        for i in 0..n {
            let s1 = lower(*s1.add(i) as u8);
            let s2 = lower(*s2.add(i) as u8);

            if s1 != s2 || s1 == 0 {
                return s1 as c_int - s2 as c_int;
            }
        }

        0
    }
}
