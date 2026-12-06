#![no_std]
#![no_main]

use core::ffi::{CStr, c_char, c_int, c_void};

extern crate alloc;

use alloc::{ffi::CString, format, vec::Vec};
use libskerry::*;
use skerry_libc as _;

type State = c_void;
type CFunction = unsafe extern "C" fn(lua: *mut State) -> c_int;

unsafe extern "C" {
    fn luaL_newstate() -> *mut State;
    fn luaL_requiref(lua: *mut State, name: *const c_char, open: CFunction, global: c_int);
    fn luaL_loadstring(lua: *mut State, s: *const c_char) -> c_int;
    fn luaL_loadbufferx(
        lua: *mut State,
        buf: *const c_char,
        len: usize,
        name: *const c_char,
        mode: *const c_char,
    ) -> c_int;
    fn lua_tolstring(lua: *mut State, index: c_int, len: *mut c_int) -> *const c_char;
    fn lua_settop(lua: *mut State, index: c_int);
    fn lua_pcallk(
        lua: *mut State,
        nargs: c_int,
        nresults: c_int,
        errfunc: c_int,
        ctx: c_int,
        k: *mut c_void,
    ) -> c_int;

    fn luaopen_base(lua: *mut State) -> c_int;
}

#[unsafe(no_mangle)]
fn main() {
    let args = libskerry::args().trim();

    if args.is_empty() {
        run_repl();
    } else {
        run_file(args);
    }
}

fn run_file(path: &str) {
    let fd = syscall::open(path, 0);

    if fd < 0 {
        println!("failed to open file: {}, error: {}", path, fd);
        exit(1)
    }

    let mut data = Vec::new();
    let mut buf = [0u8; 4096];

    loop {
        let len = syscall::read(fd as u64, &mut buf);

        if len <= 0 {
            break;
        }

        data.extend_from_slice(&buf[..len as usize]);
    }

    let name = CString::new(format!("@{}", path)).unwrap();

    unsafe {
        let lua = luaL_newstate();

        if lua.is_null() {
            println!("failed to create lua state");
            libskerry::exit(1);
        }

        luaL_requiref(lua, b"_G".as_ptr() as *const c_char, luaopen_base, 1);

        let status = match luaL_loadbufferx(
            lua,
            data.as_ptr() as *const c_char,
            data.len(),
            name.as_ptr(),
            core::ptr::null(),
        ) {
            0 => lua_pcallk(lua, 0, 0, 0, 0, core::ptr::null_mut()),
            err => err,
        };

        if status != 0 {
            let msg = lua_tolstring(lua, -1, core::ptr::null_mut());

            if !msg.is_null() {
                let str = CStr::from_ptr(msg).to_string_lossy();
                println!("{}", str);
            }
        }
    }
}

fn run_repl() {
    unsafe {
        let lua = luaL_newstate();

        if lua.is_null() {
            println!("failed to create lua state");
            libskerry::exit(1);
        }

        luaL_requiref(lua, b"_G".as_ptr() as *const c_char, luaopen_base, 1);

        loop {
            print!("> ");
            let line = io::read_line();

            let status = match luaL_loadstring(lua, line.as_ptr() as *const c_char) {
                0 => lua_pcallk(lua, 0, 0, 0, 0, core::ptr::null_mut()),
                err => err,
            };

            if status != 0 {
                let msg = lua_tolstring(lua, -1, core::ptr::null_mut());

                if !msg.is_null() {
                    let str = CStr::from_ptr(msg).to_string_lossy();
                    println!("{}", str);
                }
            }

            lua_settop(lua, 0);
        }
    }
}
