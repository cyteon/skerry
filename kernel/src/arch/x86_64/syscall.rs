use x86_64::VirtAddr;

#[rustfmt::skip]
#[repr(C)]
pub struct SyscallFrame {
    // general
    pub r15: u64, pub r14: u64, pub r13: u64, pub r12: u64,
    pub r11: u64, pub r10: u64, pub r9: u64, pub r8: u64,
    pub rbp: u64, pub rdi: u64, pub rsi: u64, pub rdx: u64,
    pub rcx: u64, pub rbx: u64, pub rax: u64,

    // cpu
    pub rip: u64, pub cs: u64, pub rflags: u64, pub rsp: u64, pub ss: u64,
}

#[unsafe(naked)]
extern "C" fn entry() {
    #[rustfmt::skip]
    core::arch::naked_asm!(
        "push rax", "push rbx", "push rcx", "push rdx", "push rsi", "push rdi",
        "push rbp", "push r8", "push r9", "push r10", "push r11", "push r12",
        "push r13", "push r14", "push r15",
        "mov rdi, rsp",
        "call {handler}",
        "pop r15", "pop r14", "pop r13", "pop r12", "pop r11", "pop r10",
        "pop r9", "pop r8", "pop rbp", "pop rdi", "pop rsi", "pop rdx",
        "pop rcx", "pop rbx", "pop rax",
        "iretq",
        handler = sym handler,
    );
}

extern "C" fn handler(frame: &mut SyscallFrame) {
    crate::info!("syscall {} from {:#x}", frame.rax, frame.rip);

    let args = [
        frame.rdi, frame.rsi, frame.rdx, frame.r10, frame.r8, frame.r9,
    ];
    frame.rax = crate::syscall::dispatch(frame.rax, args) as u64;
}

pub fn entry_addr() -> VirtAddr {
    VirtAddr::new(entry as usize as u64)
}
