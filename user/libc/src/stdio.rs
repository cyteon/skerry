use alloc::boxed::Box;
use libskerry::{io, syscall};

use crate::string;
use core::ffi::{CStr, VaList, c_char, c_int, c_long, c_size_t, c_void};

#[unsafe(no_mangle)]
pub static mut errno: c_int = 0;

static mut STDIN_FILE: FILE = FILE {
    fd: 0,
    eof: false,
    error: false,
};

static mut STDOUT_FILE: FILE = FILE {
    fd: 1,
    eof: false,
    error: false,
};

static mut STDERR_FILE: FILE = FILE {
    fd: 2,
    eof: false,
    error: false,
};

#[unsafe(no_mangle)]
pub static mut stdin: *mut FILE = &raw mut STDIN_FILE;

#[unsafe(no_mangle)]
pub static mut stdout: *mut FILE = &raw mut STDOUT_FILE;

#[unsafe(no_mangle)]
pub static mut stderr: *mut FILE = &raw mut STDERR_FILE;

#[repr(C)]
pub struct FILE {
    fd: i64,
    eof: bool,
    error: bool,
}

unsafe extern "C" {
    fn vsnprintf_(buf: *mut c_char, size: c_size_t, format: *const c_char, args: VaList) -> c_int;
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn fprintf(file: *mut FILE, format: *const c_char, mut args: ...) -> c_int {
    unsafe { vfprintf(file, format, args) }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn vfprintf(file: *mut FILE, format: *const c_char, args: VaList) -> c_int {
    unsafe {
        let mut buf = [0u8; 1024];
        let len = vsnprintf_(buf.as_mut_ptr() as *mut c_char, buf.len(), format, args);

        if len < 0 {
            return len;
        }

        let file = &mut *file;
        let n = syscall::write(file.fd as u64, &buf[..len as usize]);

        n as c_int
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn sscanf(s: *const c_char, format: *const c_char, mut args: ...) -> c_int {
    -1
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn fopen(path: *const c_char, mode: *const c_char) -> *mut FILE {
    unsafe {
        let path_str = CStr::from_ptr(path).to_str().unwrap();

        let mode = CStr::from_ptr(mode).to_bytes();
        let flags = match mode.first() {
            Some(b'r') => 0,
            Some(b'w') => skerry_abi::OPEN_CREATE | skerry_abi::OPEN_TRUNCATE,
            Some(b'a') => skerry_abi::OPEN_CREATE | skerry_abi::OPEN_APPEND,
            _ => return core::ptr::null_mut(),
        };

        let fd = syscall::open(path_str, flags);

        if fd < 0 {
            return core::ptr::null_mut();
        }

        Box::into_raw(Box::new(FILE {
            fd,
            eof: false,
            error: false,
        }))
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn fclose(file: *mut FILE) -> c_int {
    -1
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn fread(
    ptr: *mut c_void,
    size: c_size_t,
    n: c_size_t,
    file: *mut FILE,
) -> c_size_t {
    unsafe {
        let file = &mut *file;
        let buf = core::slice::from_raw_parts_mut(ptr as *mut u8, size * n);
        let len = io::read(file.fd as u64, buf);

        if len < 0 {
            file.error = true;
            return 0;
        }

        len as c_size_t
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn fwrite(
    ptr: *const c_void,
    size: c_size_t,
    n: c_size_t,
    file: *mut FILE,
) -> c_size_t {
    unsafe {
        let file = &mut *file;
        let size = size * n;

        let buf = core::slice::from_raw_parts(ptr as *const u8, size);
        let mut written = 0;

        while written < size {
            let n = syscall::write(file.fd as u64, &buf[written..]);

            if n < 0 {
                file.error = true;
                break;
            }

            written += n as usize;
        }

        written / size
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn fseek(file: *mut FILE, offset: c_long, whence: c_int) -> c_int {
    unsafe {
        let file = &mut *file;
        let pos = io::lseek(file.fd as u64, offset as u64, whence as u64);

        if pos < 0 {
            file.error = true;
            return -1;
        }

        0
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn ftell(file: *mut FILE) -> c_long {
    unsafe {
        let file = &mut *file;
        let pos = io::lseek(file.fd as u64, 0, skerry_abi::SEEK_CUR);

        if pos < 0 {
            file.error = true;
            return -1;
        }

        pos as c_long
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn fflush(file: *mut FILE) -> c_int {
    -1
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn remove(path: *const c_char) -> c_int {
    -1
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn rename(old_path: *const c_char, new_path: *const c_char) -> c_int {
    -1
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

#[unsafe(no_mangle)]
pub unsafe extern "C" fn getc(file: *mut FILE) -> c_int {
    todo!();
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn feof(file: *mut FILE) -> c_int {
    todo!();
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn ferror(file: *mut FILE) -> c_int {
    todo!();
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn freopen(
    path: *const c_char,
    mode: *const c_char,
    file: *mut FILE,
) -> *mut FILE {
    todo!();
}
