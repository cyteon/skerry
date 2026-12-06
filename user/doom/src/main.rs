#![no_std]
#![no_main]

use core::ffi::{c_char, c_int, c_uchar};

use libskerry::*;
use skerry_libc as _;

const WIDTH: u64 = 1280;
const HEIGHT: u64 = 800;

unsafe extern "C" {
    fn doomgeneric_Create(argc: i32, argv: *const *const c_char) -> i32;
    fn doomgeneric_Tick() -> i32;

    static mut DG_ScreenBuffer: *mut u32;
}

#[unsafe(no_mangle)]
fn main() {
    syscall::fb_acquire();

    let argv: [*const c_char; 3] = [
        c"doom".as_ptr(),
        c"-iwad".as_ptr(),
        c"/data/doom1.wad".as_ptr(),
    ];

    unsafe {
        doomgeneric_Create(argv.len() as i32, argv.as_ptr());

        loop {
            doomgeneric_Tick();
        }
    };
}

#[unsafe(no_mangle)]
pub extern "C" fn DG_Init() {}

#[unsafe(no_mangle)]
pub extern "C" fn DG_DrawFrame() {
    unsafe {
        syscall::fb_blit(DG_ScreenBuffer as u64, WIDTH, HEIGHT);
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn DG_SleepMs(ms: u32) {}

#[unsafe(no_mangle)]
pub extern "C" fn DG_GetTicksMs() -> u32 {
    syscall::uptime_ms() as u32
}

#[unsafe(no_mangle)]
pub extern "C" fn DG_GetKey(pressed: *mut c_int, key: *mut c_uchar) -> c_int {
    0
}

#[unsafe(no_mangle)]
pub extern "C" fn DG_SetWindowTitle(title: *const c_char) {}
