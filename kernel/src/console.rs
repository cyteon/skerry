use spin::mutex::Mutex;

use crate::{
    drivers::framebuffer::info,
    lib::font::{self, Font},
};

pub struct Console {
    font: Font,
    col: usize,
    row: usize,
}

const MARGIN: usize = 2;

pub static CONSOLE: Mutex<Option<Console>> = Mutex::new(None);

pub fn init() {
    let font = font::parse_font();

    let console = Console {
        font,
        col: 0,
        row: 0,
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
}
