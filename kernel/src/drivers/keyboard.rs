use pc_keyboard::{DecodedKey, HandleControl, KeyEvent, PS2Keyboard, ScancodeSet1, layouts};
use spin::Mutex;

use crate::arch::instructions::without_interrupts;

struct RawBuffer {
    buffer: [u8; 128],
    head: usize,
    tail: usize,
    len: usize,
}

impl RawBuffer {
    pub fn push(&mut self, byte: u8) {
        if self.len == self.buffer.len() {
            return;
        }

        self.buffer[self.head] = byte;
        self.head = (self.head + 1) % self.buffer.len();
        self.len += 1;
    }

    pub fn pop(&mut self) -> Option<u8> {
        if self.len == 0 {
            return None;
        }

        let byte = self.buffer[self.tail];
        self.tail = (self.tail + 1) % self.buffer.len();
        self.len -= 1;

        Some(byte)
    }
}

static SCANCODES: Mutex<RawBuffer> = Mutex::new(RawBuffer {
    buffer: [0; 128],
    head: 0,
    tail: 0,
    len: 0,
});

static KEYBOARD: Mutex<PS2Keyboard<layouts::No105Key, ScancodeSet1>> =
    Mutex::new(PS2Keyboard::new(
        ScancodeSet1::new(),
        layouts::No105Key,
        HandleControl::Ignore,
    ));

pub enum Key {
    Char(char),
}

pub fn push_scancode(byte: u8) {
    let mut scancodes = SCANCODES.lock();
    scancodes.push(byte);
}

fn pop_scancode() -> Option<u8> {
    without_interrupts(|| {
        let mut scancodes = SCANCODES.lock();
        let byte = scancodes.pop()?;

        Some(byte)
    })
}

pub fn next_key() -> Option<Key> {
    while let Some(scancode) = pop_scancode() {
        let mut keyboard = KEYBOARD.lock();

        if let Ok(Some(event)) = keyboard.add_byte(scancode) {
            if let Some(key) = keyboard.process_keyevent(event) {
                match key {
                    DecodedKey::Unicode(c) => return Some(Key::Char(c)),
                    DecodedKey::RawKey(_) => {}
                }
            }
        }
    }

    None
}

pub fn next_char() -> Option<char> {
    match next_key()? {
        Key::Char(c) => Some(c),
    }
}

pub fn next_key_raw() -> Option<DecodedKey> {
    while let Some(scancode) = pop_scancode() {
        let mut keyboard = KEYBOARD.lock();

        if let Ok(Some(event)) = keyboard.add_byte(scancode) {
            return keyboard.process_keyevent(event);
        }
    }

    None
}

pub fn next_event() -> Option<KeyEvent> {
    while let Some(scancode) = pop_scancode() {
        let mut keyboard = KEYBOARD.lock();

        if let Ok(Some(event)) = keyboard.add_byte(scancode) {
            keyboard.process_keyevent(event.clone());
            return Some(event);
        }
    }

    None
}
