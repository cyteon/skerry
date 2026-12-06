use core::{
    fmt,
    sync::atomic::{AtomicU32, Ordering},
};

use spin::mutex::Mutex;

use crate::{
    arch::instructions::without_interrupts,
    drivers::{
        framebuffer::{self, info},
        serial::_serial_print,
    },
    lib::font::{self, FONT, Font},
};

enum Ansi {
    Normal,
    Esc,
    Csi(u32),
}

pub struct Console {
    font: Font,
    pub col: usize,
    pub row: usize,
    ansi: Ansi,
}

const MARGIN: usize = 4;

static COLOR: AtomicU32 = AtomicU32::new(0xFFFFFF);
pub static CONSOLE: Mutex<Option<Console>> = Mutex::new(None);

pub fn init() {
    let font = font::parse_font();

    let console = Console {
        font,
        col: 0,
        row: 0,
        ansi: Ansi::Normal,
    };

    *CONSOLE.lock() = Some(console);

    crate::info!("console initialized");
}

impl Console {
    fn cols(&self) -> usize {
        (info().width - MARGIN * 2) / self.font.width
    }

    fn rows(&self) -> usize {
        (info().height - MARGIN * 2) / self.font.height
    }

    pub fn set_pixel(&mut self, x: usize, y: usize, color: u32) {
        let offset = y * info().pitch + x * 4;

        unsafe {
            info().addr.add(offset).cast::<u32>().write_volatile(color);
        }
    }

    fn draw_char(&mut self, char: char, color: u32) {
        let start = self.font.glyph_start + char as usize * self.font.bpg;
        let glyph = &FONT[start..(start + self.font.bpg)];

        let bpr = (self.font.width + 7) / 8;

        let px = MARGIN + self.col * self.font.width;
        let py = MARGIN + self.row * self.font.height;

        for y in 0..self.font.height {
            for x in 0..self.font.width {
                let byte = glyph[y * bpr + x / 8];
                let on = byte & (0x80 >> (x % 8)) != 0;
                let color = if on { color } else { 0 };

                self.set_pixel(px + x, py + y, color);
            }
        }
    }

    fn newline(&mut self) {
        self.col = 0;
        self.row += 1;

        if self.row >= self.rows() {
            self.scroll();
            self.row -= 1;
        }
    }

    fn scroll(&mut self) {
        let line = self.font.height * info().pitch;
        let top = MARGIN * info().pitch;
        let band = self.rows() * info().pitch * self.font.height;

        unsafe {
            core::ptr::copy(
                info().addr.add(top + line),
                info().addr.add(top),
                band - line,
            );

            core::ptr::write_bytes(info().addr.add(top + band - line), 0, line);
        }
    }

    fn backspace(&mut self) {
        if self.col > 0 {
            self.col -= 1;
            self.draw_char(' ', 0);
        }
    }

    pub fn write_char(&mut self, char: char) {
        match char {
            '\n' => self.newline(),

            '\x08' => self.backspace(),

            _ => {
                if self.col >= self.cols() {
                    self.newline();
                }

                self.draw_char(char, COLOR.load(Ordering::Relaxed));
                self.col += 1;
            }
        }
    }

    fn sgr(&mut self, code: u32) {
        let color = match code {
            0 => 0xFFFFFF,
            30 => 0x000000,
            31 => 0xFF0000,
            32 => 0x00FF00,
            33 => 0xFFFF00,
            34 => 0x0000FF,
            35 => 0xFF00FF,
            36 => 0x00FFFF,
            37 => 0xFFFFFF,
            90 => 0x808080,
            _ => return,
        };

        COLOR.store(color, Ordering::Relaxed);
    }
}

impl fmt::Write for Console {
    fn write_str(&mut self, string: &str) -> fmt::Result {
        for char in string.chars() {
            match self.ansi {
                Ansi::Normal => match char {
                    '\x1b' => self.ansi = Ansi::Esc,
                    _ => self.write_char(char),
                },

                Ansi::Esc => {
                    self.ansi = if char == '[' {
                        Ansi::Csi(0)
                    } else {
                        Ansi::Normal
                    };
                }

                Ansi::Csi(code) => match char {
                    '0'..='9' => {
                        let code = code * 10 + (char as u32 - '0' as u32);
                        self.ansi = Ansi::Csi(code);
                    }

                    ';' => self.ansi = Ansi::Csi(0),

                    'm' => {
                        self.sgr(code);
                        self.ansi = Ansi::Normal;
                    }

                    _ => self.ansi = Ansi::Normal,
                },
            }
        }

        Ok(())
    }
}

pub fn _print(args: fmt::Arguments) {
    without_interrupts(|| {
        use fmt::Write;

        _serial_print(args);

        if !framebuffer::is_owned()
            && let Some(console) = &mut *CONSOLE.lock()
        {
            let _ = console.write_fmt(args);
        }
    });
}

#[macro_export]
macro_rules! print {
    ($($arg:tt)*) => ($crate::console::_print(format_args!($($arg)*)));
}

#[macro_export]
macro_rules! println {
    () => ($crate::print!("\n"));
    ($($arg:tt)*) => ($crate::print!("{}\n", format_args!($($arg)*)));
}
