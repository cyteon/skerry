use alloc::format;

use crate::{fs, tasks::with_current, tty};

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

pub fn open(path: &str, flags: u64) -> Result<usize, i64> {
    with_current(|task| {
        let path = fs::resolve(&task.cwd, path);

        let create = flags & skerry_abi::OPEN_CREATE != 0;
        let truncate = flags & skerry_abi::OPEN_TRUNCATE != 0;
        let append = flags & skerry_abi::OPEN_APPEND != 0;

        let mut fs = fs::FS.lock();
        let ino = match fs.lookup(&path) {
            Ok(ino) => ino,
            Err(fs::FsError::NotFound) => {
                if create {
                    fs.create_file_path(&path)
                        .map_err(|_| skerry_abi::ERR_INVALID)?
                } else {
                    return Err(skerry_abi::ERR_NOT_FOUND);
                }
            }

            Err(_) => return Err(skerry_abi::ERR_INVALID),
        };

        if truncate {
            fs.truncate(ino).map_err(|_| skerry_abi::ERR_INVALID)?;
        }

        let file = fs.node(ino).map_err(|_| skerry_abi::ERR_NOT_FOUND)?;

        let fd_entry = match &file.kind {
            fs::Kind::File(data) => Fd::File {
                ino,
                offset: if append { data.len() } else { 0 },
            },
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
            Some(tty::read(buf))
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

pub fn lseek(fd: usize, offset: i64, whence: u64) -> Result<u64, i64> {
    let fd_entry =
        with_current(|task| task.fds.get(fd).copied().flatten()).ok_or(skerry_abi::ERR_BAD_FD)?;

    let Fd::File {
        ino,
        offset: current_offset,
    } = fd_entry
    else {
        return Err(skerry_abi::ERR_INVALID);
    };

    let base = match whence {
        skerry_abi::SEEK_SET => 0,
        skerry_abi::SEEK_CUR => current_offset as i64,
        skerry_abi::SEEK_END => {
            let fs = fs::FS.lock();
            let file = fs.node(ino).map_err(|_| skerry_abi::ERR_NOT_FOUND)?;
            let fs::Kind::File(data) = &file.kind else {
                return Err(skerry_abi::ERR_INVALID);
            };

            data.len() as i64
        }
        _ => return Err(skerry_abi::ERR_INVALID),
    };

    let new_offset = base.checked_add(offset).ok_or(skerry_abi::ERR_INVALID)?;
    with_current(|task| {
        task.fds[fd] = Some(Fd::File {
            ino,
            offset: new_offset as usize,
        })
    });

    Ok(new_offset as u64)
}
