#![no_std]
#![no_main]

extern crate alloc;

use core::{
    panic::PanicInfo,
    sync::atomic::{AtomicPtr, AtomicUsize, Ordering},
};

pub mod heap;
pub mod io;
pub mod syscall;

static ARGS_PTR: AtomicPtr<u8> = AtomicPtr::new(core::ptr::null_mut());
static ARGS_LEN: AtomicUsize = AtomicUsize::new(0);

#[unsafe(no_mangle)]
extern "C" fn _start(args_ptr: *mut u8, args_len: usize) -> ! {
    ARGS_PTR.store(args_ptr, Ordering::Relaxed);
    ARGS_LEN.store(args_len, Ordering::Relaxed);

    unsafe extern "Rust" {
        fn main();
    }

    unsafe { main() };
    syscall::exit(0);
}

pub fn args() -> &'static str {
    let len = ARGS_LEN.load(Ordering::Relaxed);

    if len == 0 {
        return "";
    }

    let ptr = ARGS_PTR.load(Ordering::Relaxed);
    let bytes = unsafe { core::slice::from_raw_parts(ptr, len) };
    core::str::from_utf8(bytes).unwrap_or("")
}

pub fn exit(code: i64) -> ! {
    syscall::exit(code);
}

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    println!("{}", _info);
    syscall::exit(101);
}
