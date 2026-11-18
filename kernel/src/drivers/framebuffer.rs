use limine::request::FramebufferRequest;
use spin::once::Once;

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
