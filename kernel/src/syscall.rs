use alloc::{format, vec::Vec};
use pc_keyboard::{KeyCode, KeyState};

use crate::{
    drivers::{framebuffer, keyboard},
    fs,
    lib::fds,
    tasks::{self, with_current},
    time, tty,
};

pub fn dispatch(number: u64, args: [u64; 6]) -> i64 {
    match number {
        skerry_abi::WRITE => sys_write(args[0], args[1], args[2]),
        skerry_abi::READ => fds::read(args[0] as usize, args[1] as *mut u8, args[2] as usize)
            .unwrap_or(skerry_abi::ERR_BAD_FD as usize) as i64,
        skerry_abi::EXEC => sys_exec(args[0], args[1], args[2], args[3]),
        skerry_abi::SBRK => tasks::sbrk(args[0]),
        skerry_abi::OPEN => sys_open(args[0], args[1], args[2]),
        skerry_abi::STAT => sys_stat(args[0], args[1]),
        skerry_abi::EXIT => sys_exit(args[0]),
        skerry_abi::WAIT => wait(args[0]),
        skerry_abi::CONSOLE_MODE => sys_console_mode(args[0]),
        skerry_abi::CHDIR => sys_chdir(args[0], args[1]),
        skerry_abi::GETCWD => sys_getcwd(args[0], args[1]),
        skerry_abi::MKDIR => sys_mkdir(args[0], args[1]),
        skerry_abi::LSEEK => sys_lseek(args[0], args[1], args[2]),
        skerry_abi::UPTIME_MS => sys_uptime_ms(),
        skerry_abi::FB_ACQUIRE => sys_fb_acquire(),
        skerry_abi::FB_BLIT => sys_fb_blit(args[0], args[1], args[2]),
        skerry_abi::KEY_EVENT => sys_key_event(),

        _ => skerry_abi::ERR_NO_SYSCALL,
    }
}

fn sys_exit(code: u64) -> ! {
    tasks::exit_current(code);
}

fn sys_write(fd: u64, ptr: u64, len: u64) -> i64 {
    if fd != skerry_abi::STDOUT && fd != skerry_abi::STDERR {
        return skerry_abi::ERR_BAD_FD;
    }

    let Some(bytes) = slice(ptr, len) else {
        return skerry_abi::ERR_BAD_ADDR;
    };

    for &byte in bytes {
        crate::print!("{}", byte as char);
    }

    len as i64
}

fn sys_exec(name_ptr: u64, name_len: u64, arg_ptr: u64, arg_len: u64) -> i64 {
    let Some(name_bytes) = slice(name_ptr, name_len) else {
        return skerry_abi::ERR_BAD_ADDR;
    };
    let Ok(name) = core::str::from_utf8(name_bytes) else {
        return skerry_abi::ERR_INVALID;
    };

    let Some(arg_bytes) = slice(arg_ptr, arg_len) else {
        return skerry_abi::ERR_BAD_ADDR;
    };

    let mut args_buf = [0u8; 256];
    args_buf[..arg_bytes.len()].copy_from_slice(arg_bytes);
    let args = &args_buf[..arg_bytes.len()];

    let temp;
    let mut name = name;

    if !name.starts_with("/") {
        temp = format!("/bin/{}", name);
        name = temp.as_str();
    };

    let current = tasks::get_current().unwrap();

    let result = tasks::spawn_user(name, args, Some(current.id));

    if let Err(err) = result {
        return err;
    }

    result.unwrap()
}

fn sys_open(path_ptr: u64, path_len: u64, flags: u64) -> i64 {
    let Some(path_bytes) = slice(path_ptr, path_len) else {
        return skerry_abi::ERR_BAD_ADDR;
    };

    let Ok(path) = core::str::from_utf8(path_bytes) else {
        return skerry_abi::ERR_INVALID;
    };

    let fs_flag = match flags {
        0 => fs::OpenMode::None,
        skerry_abi::OPEN_CREATE => fs::OpenMode::Create,
        skerry_abi::OPEN_TRUCATE => fs::OpenMode::Truncate,
        skerry_abi::OPEN_APPEND => fs::OpenMode::Append,
        _ => return skerry_abi::ERR_INVALID,
    };

    match fds::open(path, fs_flag) {
        Ok(fd) => fd as i64,
        Err(err) => err,
    }
}

fn sys_stat(path_ptr: u64, path_len: u64) -> i64 {
    let Some(path_bytes) = slice(path_ptr, path_len) else {
        return skerry_abi::ERR_BAD_ADDR;
    };

    let Ok(path) = core::str::from_utf8(path_bytes) else {
        return skerry_abi::ERR_INVALID;
    };

    let cwd = with_current(|task| task.cwd.clone());
    let path = fs::resolve(&cwd, path);

    let fs = fs::FS.lock();
    let ino = match fs.lookup(&path) {
        Ok(ino) => ino,
        Err(_) => {
            let Ok(ino) = fs.lookup(&format!("/bin/{}", path)) else {
                return skerry_abi::ERR_NOT_FOUND;
            };

            ino
        }
    };

    let node = match fs.node(ino) {
        Ok(node) => node,
        Err(_) => return skerry_abi::ERR_NOT_FOUND,
    };

    match node.kind {
        fs::Kind::File(_) => skerry_abi::STAT_TYPE_FILE as i64,
        fs::Kind::Dir(_) => skerry_abi::STAT_TYPE_DIR as i64,
    }
}

fn wait(pid: u64) -> i64 {
    tasks::wait(pid)
}

fn sys_console_mode(mode: u64) -> i64 {
    match mode {
        skerry_abi::CONSOLE_COOKED => {
            tty::set_mode(tty::ConsoleMode::Cooked);
            0
        }

        skerry_abi::CONSOLE_RAW => {
            tty::set_mode(tty::ConsoleMode::Raw);
            0
        }

        _ => skerry_abi::ERR_INVALID,
    }
}

fn sys_chdir(path_ptr: u64, path_len: u64) -> i64 {
    let Some(path_bytes) = slice(path_ptr, path_len) else {
        return skerry_abi::ERR_BAD_ADDR;
    };

    let Ok(path) = core::str::from_utf8(path_bytes) else {
        return skerry_abi::ERR_INVALID;
    };

    with_current(|task| {
        let new_cwd = fs::resolve(&task.cwd, path);

        let fs = fs::FS.lock();
        match fs.lookup(&new_cwd) {
            Ok(ino) => {
                let node = fs.node(ino).map_err(|_| skerry_abi::ERR_NOT_FOUND);

                if let Ok(file) = node {
                    if let fs::Kind::File(_) = file.kind {
                        return skerry_abi::ERR_NOT_DIR;
                    }
                }
            }

            Err(_) => return skerry_abi::ERR_NOT_FOUND,
        }

        task.cwd = new_cwd;
        0
    })
}

fn sys_getcwd(buf_ptr: u64, buf_len: u64) -> i64 {
    let cwd = with_current(|task| task.cwd.clone());
    let cwd_bytes = cwd.as_bytes();

    if cwd_bytes.len() > buf_len as usize {
        return skerry_abi::ERR_INVALID;
    }

    let Some(buf) = slice_mut(buf_ptr, buf_len) else {
        return skerry_abi::ERR_BAD_ADDR;
    };

    buf[..cwd_bytes.len()].copy_from_slice(cwd_bytes);
    cwd_bytes.len() as i64
}

fn sys_mkdir(path_ptr: u64, path_len: u64) -> i64 {
    let Some(path_bytes) = slice(path_ptr, path_len) else {
        return skerry_abi::ERR_BAD_ADDR;
    };

    let Ok(path) = core::str::from_utf8(path_bytes) else {
        return skerry_abi::ERR_INVALID;
    };

    with_current(|task| {
        let path = fs::resolve(&task.cwd, path);

        let mut fs = fs::FS.lock();

        let parts = path
            .split('/')
            .filter(|s| !s.is_empty())
            .collect::<Vec<_>>();

        let parent_path = format!("/{}", parts[..parts.len() - 1].join("/"));
        let parent_ino = match fs.lookup(&parent_path) {
            Ok(ino) => ino,
            Err(_) => return skerry_abi::ERR_NOT_FOUND,
        };

        match fs.create_dir(parent_ino, parts[parts.len() - 1]) {
            Err(fs::FsError::InvalidName) => skerry_abi::ERR_INVALID,
            Err(fs::FsError::NotFound) => skerry_abi::ERR_NOT_FOUND,
            Err(fs::FsError::AlreadyExists) => skerry_abi::ERR_EXISTS,
            Err(fs::FsError::NotADirectory) => skerry_abi::ERR_NOT_DIR,
            Err(_) => skerry_abi::ERR,
            Ok(_) => 0,
        }
    })
}

fn sys_lseek(fd: u64, offset: u64, whence: u64) -> i64 {
    let result = fds::lseek(fd as usize, offset as i64, whence);

    match result {
        Ok(pos) => pos as i64,
        Err(err) => err,
    }
}

fn sys_uptime_ms() -> i64 {
    time::now_ms() as i64
}

fn sys_fb_acquire() -> i64 {
    if framebuffer::acquire(tasks::current() as usize) {
        0
    } else {
        skerry_abi::ERR_BUSY
    }
}

fn sys_fb_blit(ptr: u64, width: u64, height: u64) -> i64 {
    let len = width * height * 4;

    let Some(src) = slice(ptr, len) else {
        return skerry_abi::ERR_BAD_ADDR;
    };

    framebuffer::blit(
        tasks::current() as usize,
        src,
        width as usize,
        height as usize,
    );

    0
}

pub fn sys_key_event() -> i64 {
    while let Some(event) = keyboard::next_event() {
        let Some(code) = abi_key(event.code) else {
            continue;
        };

        let pressed = match event.state {
            KeyState::Down => skerry_abi::KEY_PRESSED,
            KeyState::Up => 0,
            _ => continue,
        };

        return pressed | code as i64;
    }

    0
}

fn slice_mut(ptr: u64, len: u64) -> Option<&'static mut [u8]> {
    Some(unsafe { core::slice::from_raw_parts_mut(ptr as *mut u8, len as usize) })
}

fn slice(ptr: u64, len: u64) -> Option<&'static [u8]> {
    Some(unsafe { core::slice::from_raw_parts(ptr as *const u8, len as usize) })
}

fn abi_key(code: KeyCode) -> Option<u64> {
    Some(match code {
        KeyCode::ArrowUp => skerry_abi::KEY_UP,
        KeyCode::ArrowDown => skerry_abi::KEY_DOWN,
        KeyCode::ArrowLeft => skerry_abi::KEY_LEFT,
        KeyCode::ArrowRight => skerry_abi::KEY_RIGHT,
        KeyCode::Backspace => skerry_abi::KEY_BACKSPACE,
        KeyCode::Return => skerry_abi::KEY_ENTER,
        KeyCode::Spacebar => skerry_abi::KEY_SPACE,
        KeyCode::LControl | KeyCode::RControl => skerry_abi::KEY_CTRL,
        KeyCode::LShift | KeyCode::RShift => skerry_abi::KEY_SHIFT,
        KeyCode::LAlt => skerry_abi::KEY_ALT,
        KeyCode::Tab => skerry_abi::KEY_TAB,
        KeyCode::Escape => skerry_abi::KEY_ESC,
        KeyCode::A => b'a' as u64,
        KeyCode::B => b'b' as u64,
        KeyCode::C => b'c' as u64,
        KeyCode::D => b'd' as u64,
        KeyCode::E => b'e' as u64,
        KeyCode::F => b'f' as u64,
        KeyCode::G => b'g' as u64,
        KeyCode::H => b'h' as u64,
        KeyCode::I => b'i' as u64,
        KeyCode::J => b'j' as u64,
        KeyCode::K => b'k' as u64,
        KeyCode::L => b'l' as u64,
        KeyCode::M => b'm' as u64,
        KeyCode::N => b'n' as u64,
        KeyCode::O => b'o' as u64,
        KeyCode::P => b'p' as u64,
        KeyCode::Q => b'q' as u64,
        KeyCode::R => b'r' as u64,
        KeyCode::S => b's' as u64,
        KeyCode::T => b't' as u64,
        KeyCode::U => b'u' as u64,
        KeyCode::V => b'v' as u64,
        KeyCode::W => b'w' as u64,
        KeyCode::X => b'x' as u64,
        KeyCode::Y => b'y' as u64,
        KeyCode::Z => b'z' as u64,
        KeyCode::Key1 => b'1' as u64,
        KeyCode::Key2 => b'2' as u64,
        KeyCode::Key3 => b'3' as u64,
        KeyCode::Key4 => b'4' as u64,
        KeyCode::Key5 => b'5' as u64,
        KeyCode::Key6 => b'6' as u64,
        KeyCode::Key7 => b'7' as u64,
        KeyCode::Key8 => b'8' as u64,
        KeyCode::Key9 => b'9' as u64,
        KeyCode::Key0 => b'0' as u64,
        _ => return None,
    })
}
