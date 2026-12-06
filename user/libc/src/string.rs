use core::ffi::{c_char, c_int, c_size_t, c_void};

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

#[unsafe(no_mangle)]
pub unsafe extern "C" fn strcmp(s1: *const c_char, s2: *const c_char) -> c_int {
    unsafe {
        let mut i = 0;

        loop {
            let s1 = *s1.add(i);
            let s2 = *s2.add(i);

            if s1 != s2 || s1 == 0 {
                return s1 as c_int - s2 as c_int;
            }

            i += 1;
        }
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn strncmp(s1: *const c_char, s2: *const c_char, n: c_size_t) -> c_int {
    unsafe {
        for i in 0..n {
            let s1 = *s1.add(i);
            let s2 = *s2.add(i);

            if s1 != s2 || s1 == 0 {
                return s1 as c_int - s2 as c_int;
            }
        }

        0
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn strcpy(dest: *mut c_char, src: *const c_char) -> *mut c_char {
    todo!();
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn strncpy(
    dest: *mut c_char,
    src: *const c_char,
    n: c_size_t,
) -> *mut c_char {
    unsafe {
        let mut i = 0;

        while i < n && *src.add(i) != 0 {
            *dest.add(i) = *src.add(i);
            i += 1;
        }

        while i < n {
            *dest.add(i) = 0;
            i += 1;
        }

        dest
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn strcat(dest: *mut c_char, src: *const c_char) -> *mut c_char {
    todo!();
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn strchr(s: *const c_char, c: c_int) -> *mut c_char {
    unsafe {
        let cchar = c as c_char;
        let mut p = s;

        loop {
            if *p == cchar {
                return p as *mut c_char;
            }

            if *p == 0 {
                return core::ptr::null_mut();
            }

            p = p.add(1);
        }
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn strrchr(s: *const c_char, c: c_int) -> *mut c_char {
    unsafe {
        let cchar = c as c_char;
        let mut p = s;
        let mut last: *const c_char = core::ptr::null();

        loop {
            if *p == cchar {
                last = p;
            }

            if *p == 0 {
                return last as *mut c_char;
            }

            p = p.add(1);
        }
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn strstr(haystack: *const c_char, needle: *const c_char) -> *mut c_char {
    todo!();
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn strdup(s: *const c_char) -> *mut c_char {
    todo!();
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn strpbrk(s: *const c_char, accept: *const c_char) -> *mut c_char {
    todo!();
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn strspn(s: *const c_char, accept: *const c_char) -> c_size_t {
    todo!();
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn strerror(errnum: c_int) -> *mut c_char {
    todo!();
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn strcoll(s1: *const c_char, s2: *const c_char) -> c_int {
    todo!();
}
