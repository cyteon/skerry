use alloc::format;
use spin::Mutex;

use crate::{drivers::keyboard, fs, tty};

#[derive(Copy, Clone)]
enum Fd {
    Console,
    File { ino: usize, offset: usize },
    Dir { ino: usize, offest: usize },
}

static FDS: Mutex<[Option<Fd>; 16]> = Mutex::new([None; 16]);

pub fn reset() {
    let mut fds = FDS.lock();
    *fds = [None; 16];

    fds[0] = Some(Fd::Console);
    fds[1] = Some(Fd::Console);
    fds[2] = Some(Fd::Console);
}

pub fn open(path: &str) -> Result<usize, i64> {
    let fs = fs::FS.lock();
    let ino = fs.lookup(path).map_err(|_| skerry_abi::ERR_NOT_FOUND)?;
    let file = fs.node(ino).map_err(|_| skerry_abi::ERR_NOT_FOUND)?;

    let mut fds = FDS.lock();
    let fd = fds
        .iter()
        .position(|fd| fd.is_none())
        .ok_or(skerry_abi::ERR_TOO_MANY_FILES)?;

    let fd_entry = match file.kind {
        fs::Kind::File(_) => Fd::File { ino, offset: 0 },
        fs::Kind::Dir(_) => Fd::Dir { ino, offest: 0 },
    };

    fds[fd] = Some(fd_entry);
    Ok(fd)
}

pub fn read(fd: usize, ptr: *mut u8, len: usize) -> Option<usize> {
    let mut fds = FDS.lock();
    let fd_entry = fds.get_mut(fd)?.as_mut()?;

    match fd_entry {
        Fd::Console => {
            if fd != skerry_abi::STDIN as usize {
                return None;
            }

            let buf = unsafe { core::slice::from_raw_parts_mut(ptr, len) };

            loop {
                while let Some(char) = keyboard::next_char() {
                    if tty::input(char) {
                        return Some(tty::get_line(buf));
                    }
                }

                x86_64::instructions::interrupts::enable_and_hlt();
            }
        }

        Fd::Dir { ino, offest } => {
            let fs = fs::FS.lock();
            let dir = fs.node(*ino).ok()?;
            let fs::Kind::Dir(entries) = &dir.kind else {
                return None;
            };

            let buf = unsafe { core::slice::from_raw_parts_mut(ptr, len) };
            let mut bytes_read = 0;

            for entry in entries.iter().skip(*offest) {
                let entry_str = format!("{}\n", entry.0);
                let entry_bytes = entry_str.as_bytes();

                if bytes_read + entry_bytes.len() > len {
                    break;
                }

                buf[bytes_read..bytes_read + entry_bytes.len()].copy_from_slice(entry_bytes);
                bytes_read += entry_bytes.len();
                *offest += 1;
            }

            return Some(bytes_read);
        }

        Fd::File { ino, offset } => {
            let fs = fs::FS.lock();
            let file = fs.node(*ino).ok()?;
            let fs::Kind::File(data) = &file.kind else {
                return None;
            };

            let buf = unsafe { core::slice::from_raw_parts_mut(ptr, len) };
            let bytes_to_read = core::cmp::min(len, data.len() - *offset);

            buf[..bytes_to_read].copy_from_slice(&data[*offset..*offset + bytes_to_read]);
            *offset += bytes_to_read;

            return Some(bytes_to_read);
        }
    }
}

pub fn close(fd: usize) {
    let mut fds = FDS.lock();
    if fd >= fds.len() || fds[fd].is_none() || matches!(fds[fd], Some(Fd::Console)) {
        return;
    }

    fds[fd] = None;
}
