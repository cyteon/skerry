use alloc::format;

use crate::{drivers::keyboard, fs, tasks::with_current, tty};

#[derive(Copy, Clone)]
pub enum Fd {
    Console,
    File { ino: usize, offset: usize },
    Dir { ino: usize, offest: usize },
}

pub fn new() -> [Option<Fd>; 16] {
    let mut fds = [None; 16];

    fds[0] = Some(Fd::Console);
    fds[1] = Some(Fd::Console);
    fds[2] = Some(Fd::Console);

    fds
}

pub fn open(path: &str) -> Result<usize, i64> {
    with_current(|task| {
        let fs = fs::FS.lock();
        let ino = fs.lookup(path).map_err(|_| skerry_abi::ERR_NOT_FOUND)?;
        let file = fs.node(ino).map_err(|_| skerry_abi::ERR_NOT_FOUND)?;

        let fd_entry = match file.kind {
            fs::Kind::File(_) => Fd::File { ino, offset: 0 },
            fs::Kind::Dir(_) => Fd::Dir { ino, offest: 0 },
        };

        let fd = task
            .fds
            .iter()
            .position(|fd| fd.is_none())
            .ok_or(skerry_abi::ERR_TOO_MANY_FILES)?;

        task.fds[fd] = Some(fd_entry);
        Ok(fd)
    })
}

pub fn read(fd: usize, ptr: *mut u8, len: usize) -> Option<usize> {
    let fd_entry = with_current(|task| task.fds.get(fd).copied().flatten())?;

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

        Fd::Dir { ino, mut offest } => {
            let fs = fs::FS.lock();
            let dir = fs.node(ino).ok()?;
            let fs::Kind::Dir(entries) = &dir.kind else {
                return None;
            };

            let buf = unsafe { core::slice::from_raw_parts_mut(ptr, len) };
            let mut bytes_read = 0;

            for entry in entries.iter().skip(offest) {
                let entry_str = format!("{}\n", entry.0);
                let entry_bytes = entry_str.as_bytes();

                if bytes_read + entry_bytes.len() > len {
                    break;
                }

                buf[bytes_read..bytes_read + entry_bytes.len()].copy_from_slice(entry_bytes);
                bytes_read += entry_bytes.len();
                offest += 1;
            }

            with_current(|task| {
                task.fds[fd] = Some(Fd::Dir {
                    ino: ino,
                    offest: offest,
                })
            });

            return Some(bytes_read);
        }

        Fd::File { ino, offset } => {
            let fs = fs::FS.lock();
            let file = fs.node(ino).ok()?;
            let fs::Kind::File(data) = &file.kind else {
                return None;
            };

            let buf = unsafe { core::slice::from_raw_parts_mut(ptr, len) };
            let bytes_to_read = core::cmp::min(len, data.len() - offset);

            buf[..bytes_to_read].copy_from_slice(&data[offset..offset + bytes_to_read]);

            with_current(|task| {
                task.fds[fd] = Some(Fd::File {
                    ino: ino,
                    offset: offset + bytes_to_read,
                })
            });

            return Some(bytes_to_read);
        }
    }
}

pub fn close(fd: usize) {
    with_current(|task| {
        if fd >= task.fds.len()
            || task.fds[fd].is_none()
            || matches!(task.fds[fd], Some(Fd::Console))
        {
            return;
        }

        task.fds[fd] = None;
    });
}
