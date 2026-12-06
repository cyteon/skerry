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

fn doom_key(code: u16) -> Option<u8> {
    Some(match (code as u64) {
        skerry_abi::KEY_UP => 0xAD,
        skerry_abi::KEY_DOWN => 0xAF,
        skerry_abi::KEY_LEFT => 0xAC,
        skerry_abi::KEY_RIGHT => 0xAE,
        skerry_abi::KEY_CTRL => 0xA3,
        skerry_abi::KEY_SPACE => 0xA2,
        skerry_abi::KEY_SHIFT => 0x80 + 0x36,
        skerry_abi::KEY_ENTER => 0xD,
        skerry_abi::KEY_ESC => 0x1B,
        skerry_abi::KEY_TAB => 0x9,
        skerry_abi::KEY_ALT => 0x80 + 0x38,
        c @ 0x20..=0x7E => c as u8,
        _ => return None,
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn DG_GetKey(pressed: *mut c_int, key: *mut c_uchar) -> c_int {
    loop {
        let event = syscall::key_event();

        if event <= 0 {
            return 0;
        }

        let code = (event & 0xFFFF) as u16;

        if let Some(k) = doom_key(code) {
            unsafe {
                *pressed = (event & skerry_abi::KEY_PRESSED != 0) as c_int;
                *key = k;
            }

            return 1;
        }
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn DG_SetWindowTitle(title: *const c_char) {}
