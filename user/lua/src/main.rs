#![no_std]
#![no_main]

use core::ffi::c_void;

use libskerry::*;
use skerry_libc as _;

type State = c_void;

unsafe extern "C" {
    fn luaL_newstate() -> *mut State;
}

#[unsafe(no_mangle)]
fn main() {
    unsafe {
        let lua = luaL_newstate();
    }
}
