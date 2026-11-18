use crate::arch::gdt;

pub fn enter(entry: u64, stack_top: u64) -> ! {
    let selectors = gdt::selectors();

    unsafe {
        core::arch::asm!(
            "push {ss}",
            "push {rsp}",
            "push {rflags}",
            "push {cs}",
            "push {rip}",
            "iretq",
            ss = in(reg) selectors.user_data.0 as u64,
            rsp = in(reg) stack_top,
            rflags = in(reg) 0x202u64,
            cs = in(reg) selectors.user_code.0 as u64,
            rip = in(reg) entry,
            options(noreturn)
        );
    }
}
