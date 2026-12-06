use core::sync::atomic::{AtomicUsize, Ordering};

use limine::request::FramebufferRequest;
use spin::once::Once;

use crate::{arch::instructions::without_interrupts, console::CONSOLE};

#[unsafe(link_section = ".requests")]
static FRAMEBUFFER: FramebufferRequest = FramebufferRequest::new();

pub struct FbInfo {
    pub addr: *mut u8,
    pub width: usize,
    pub height: usize,
    pub pitch: usize,
    pub bpp: usize,
}

static INFO: Once<FbInfo> = Once::new();
static OWNER: AtomicUsize = AtomicUsize::new(usize::MAX);

unsafe impl Sync for FbInfo {}
unsafe impl Send for FbInfo {}

pub fn init() {
    let fb = FRAMEBUFFER
        .response()
        .expect("no framebuffer")
        .framebuffers()
        .first()
        .expect("no framebuffer");

    INFO.call_once(|| FbInfo {
        addr: fb.address() as *mut u8,
        width: fb.width as usize,
        height: fb.height as usize,
        pitch: fb.pitch as usize,
        bpp: fb.bpp as usize,
    });

    crate::info!("framebuffer initialized");
}

pub fn info() -> &'static FbInfo {
    INFO.get().expect("framebuffer not initialized")
}

pub fn acquire(task: usize) -> bool {
    OWNER
        .compare_exchange(usize::MAX, task, Ordering::Relaxed, Ordering::Relaxed)
        .is_ok()
}

pub fn release(task: usize) -> bool {
    OWNER
        .compare_exchange(task, usize::MAX, Ordering::Relaxed, Ordering::Relaxed)
        .is_ok()
}

pub fn is_owned() -> bool {
    OWNER.load(Ordering::Relaxed) != usize::MAX
}

pub fn blit(task: usize, src: &[u8], width: usize, height: usize) {
    if OWNER.load(Ordering::Relaxed) != task {
        return;
    }

    let fb = info();
    let wmin = width.min(fb.width);
    let hmin = height.min(fb.height);

    let x0 = (fb.width - wmin) / 2;
    let y0 = (fb.height - hmin) / 2;

    for y in 0..hmin {
        let src_row = &src[y * width * 4..][..wmin * 4];
        let dst = unsafe { fb.addr.add((y0 + y) * fb.pitch + x0 * 4) };

        unsafe {
            core::ptr::copy_nonoverlapping(src_row.as_ptr(), dst, src_row.len());
        }
    }
}

pub fn clear() {
    let fb = info();
    let size = fb.pitch * fb.height;

    unsafe {
        core::ptr::write_bytes(fb.addr, 0, size);
    }

    without_interrupts(|| {
        if let Some(console) = &mut *CONSOLE.lock() {
            console.col = 0;
            console.row = 0;
        }
    });
}
