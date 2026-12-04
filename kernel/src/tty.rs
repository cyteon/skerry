use core::sync::atomic::{AtomicUsize, Ordering};

use pc_keyboard::{DecodedKey, KeyCode};
use spin::Mutex;

use crate::{arch::instructions::without_interrupts, drivers::keyboard, tasks};

#[derive(Clone, Copy)]
pub enum ConsoleMode {
    Cooked,
    Raw,
}

static MODE: Mutex<ConsoleMode> = Mutex::new(ConsoleMode::Cooked);
static LINE: Mutex<([u8; 128], usize)> = Mutex::new(([0; 128], 0));
static WAITING_PROC: AtomicUsize = AtomicUsize::new(usize::MAX);

pub fn set_mode(mode: ConsoleMode) {
    *MODE.lock() = mode;
    *LINE.lock() = ([0; 128], 0);
}

pub fn read(dest: &mut [u8]) -> usize {
    let mode = *MODE.lock();

    match mode {
        ConsoleMode::Cooked => read_cooked(dest),
        ConsoleMode::Raw => read_raw(dest),
    }
}

pub fn input(char: char) -> bool {
    let (buf, len) = &mut *LINE.lock();

    if char == '\x08' {
        if *len > 0 {
            *len -= 1;
            crate::print!("\x08 \x08");
        }

        return false;
    }

    if *len < buf.len() {
        buf[*len] = char as u8;
        *len += 1;

        crate::print!("{}", char);
    }

    char == '\n'
}

pub fn get_line(dest: &mut [u8]) -> usize {
    let (buf, len) = &mut *LINE.lock();
    let n = (*len).min(dest.len());
    dest[..n].copy_from_slice(&buf[..n]);
    *len = 0;

    n
}

pub fn read_cooked(dest: &mut [u8]) -> usize {
    loop {
        while let Some(c) = keyboard::next_char() {
            if input(c) {
                return get_line(dest);
            }
        }

        without_interrupts(|| {
            WAITING_PROC.store(tasks::current() as usize, Ordering::Relaxed);
            tasks::block_current();
            tasks::schedule();
        });
    }
}

pub fn read_raw(dest: &mut [u8]) -> usize {
    loop {
        while let Some(key) = keyboard::next_key_raw() {
            let seq: &[u8] = match key {
                DecodedKey::Unicode(c) => {
                    dest[0] = c as u8;
                    return 1;
                }

                DecodedKey::RawKey(KeyCode::ArrowUp) => b"\x1b[A",
                DecodedKey::RawKey(KeyCode::ArrowDown) => b"\x1b[B",
                DecodedKey::RawKey(KeyCode::ArrowLeft) => b"\x1b[D",
                DecodedKey::RawKey(KeyCode::ArrowRight) => b"\x1b[C",

                _ => continue,
            };

            let n = seq.len();
            dest[..n].copy_from_slice(seq);

            return n;
        }

        without_interrupts(|| {
            WAITING_PROC.store(tasks::current() as usize, Ordering::Relaxed);
            tasks::block_current();
            tasks::schedule();
        });
    }
}

pub fn wake_reader() {
    let id = WAITING_PROC.swap(usize::MAX, Ordering::Relaxed);

    if id != usize::MAX {
        tasks::wake(id);
    }
}
