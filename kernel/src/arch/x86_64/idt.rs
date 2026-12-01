use core::fmt::Arguments;

use spin::LazyLock;
use x86_64::{
    PrivilegeLevel,
    registers::control::Cr2,
    structures::idt::{InterruptDescriptorTable, InterruptStackFrame, PageFaultErrorCode},
};

use crate::{arch::interrupts, tasks};

static IDT: LazyLock<InterruptDescriptorTable> = LazyLock::new(|| {
    let mut idt = InterruptDescriptorTable::new();
    idt.breakpoint.set_handler_fn(breakpoint_handler);
    idt.page_fault.set_handler_fn(page_fault_handler);
    idt.general_protection_fault
        .set_handler_fn(general_protection_fault_handler);
    idt.invalid_opcode.set_handler_fn(invalid_opcode_handler);
    idt.divide_error.set_handler_fn(divide_error_handler);
    idt.stack_segment_fault
        .set_handler_fn(stack_segment_fault_handler);
    idt.segment_not_present
        .set_handler_fn(segment_not_present_handler);

    idt[0xFF].set_handler_fn(interrupts::spurious_handler);
    idt[0x20].set_handler_fn(interrupts::timer_handler);

    unsafe {
        idt[0x21].set_handler_fn(interrupts::keyboard_handler);

        idt[0x80]
            .set_handler_addr(crate::arch::syscall::entry_addr())
            .set_privilege_level(PrivilegeLevel::Ring3);

        idt.double_fault
            .set_handler_fn(double_fault_handler)
            .set_stack_index(crate::arch::gdt::DOUBLE_FAULT_IST_INDEX);
    }

    idt
});

extern "x86-interrupt" fn breakpoint_handler(stack_frame: InterruptStackFrame) {
    crate::println!();
    crate::println!(
        "[{}BREAKPOINT{}]",
        crate::lib::log::ERROR,
        crate::lib::log::RESET,
    );

    crate::println!("{:#?}\n", stack_frame);
}

extern "x86-interrupt" fn page_fault_handler(
    stack_frame: InterruptStackFrame,
    error_code: PageFaultErrorCode,
) {
    let addr = Cr2::read();

    if error_code.contains(PageFaultErrorCode::USER_MODE) {
        user_fault("page fault", &stack_frame, format_args!("{:?}", error_code));
    }

    crate::println!();
    crate::println!(
        "[{}PAGE FAULT{}] at {:?}, error code: {:?}",
        crate::lib::log::ERROR,
        crate::lib::log::RESET,
        addr,
        error_code
    );

    crate::println!("{:#?}\n", stack_frame);

    crate::hlt();
}

extern "x86-interrupt" fn general_protection_fault_handler(
    stack_frame: InterruptStackFrame,
    error_code: u64,
) {
    if is_user(&stack_frame) {
        user_fault(
            "general protection fault",
            &stack_frame,
            format_args!("error code {:?}", error_code),
        );
    }

    crate::println!();
    crate::println!(
        "[{}GENERAL PROTECTION FAULT{}] error code: {}",
        crate::lib::log::ERROR,
        crate::lib::log::RESET,
        error_code
    );

    crate::println!("{:#?}\n", stack_frame);

    crate::hlt();
}

extern "x86-interrupt" fn invalid_opcode_handler(stack_frame: InterruptStackFrame) {
    if is_user(&stack_frame) {
        user_fault("invalid opcode", &stack_frame, format_args!(""));
    }

    crate::println!();
    crate::println!(
        "[{}INVALID OPCODE{}]",
        crate::lib::log::ERROR,
        crate::lib::log::RESET,
    );

    crate::println!("{:#?}\n", stack_frame);

    crate::hlt();
}

extern "x86-interrupt" fn divide_error_handler(stack_frame: InterruptStackFrame) {
    if is_user(&stack_frame) {
        user_fault("divide error", &stack_frame, format_args!(""));
    }

    crate::println!();
    crate::println!(
        "[{}DIVIDE ERROR{}]",
        crate::lib::log::ERROR,
        crate::lib::log::RESET,
    );

    crate::println!("{:#?}\n", stack_frame);

    crate::hlt();
}

extern "x86-interrupt" fn stack_segment_fault_handler(
    stack_frame: InterruptStackFrame,
    error_code: u64,
) {
    if is_user(&stack_frame) {
        user_fault(
            "stack segment fault",
            &stack_frame,
            format_args!("{:?}", error_code),
        );
    }

    crate::println!();
    crate::println!(
        "[{}STACK SEGMENT FAULT{}] error code: {}",
        crate::lib::log::ERROR,
        crate::lib::log::RESET,
        error_code
    );

    crate::println!("{:#?}\n", stack_frame);

    crate::hlt();
}

extern "x86-interrupt" fn segment_not_present_handler(
    stack_frame: InterruptStackFrame,
    error_code: u64,
) {
    if is_user(&stack_frame) {
        user_fault(
            "segment not present",
            &stack_frame,
            format_args!("{:?}", error_code),
        );
    }

    crate::println!();
    crate::println!(
        "[{}SEGMENT NOT PRESENT{}] error code: {}",
        crate::lib::log::ERROR,
        crate::lib::log::RESET,
        error_code
    );

    crate::println!("{:#?}\n", stack_frame);

    crate::hlt();
}

extern "x86-interrupt" fn double_fault_handler(
    stack_frame: InterruptStackFrame,
    error_code: u64,
) -> ! {
    crate::println!();
    crate::println!(
        "[{}DOUBLE FAULT{}] error code: {}",
        crate::lib::log::ERROR,
        crate::lib::log::RESET,
        error_code
    );

    crate::println!("{:#?}\n", stack_frame);

    crate::hlt();
}

pub fn init() {
    IDT.load();
    crate::info!("idt initialized");
}

fn is_user(frame: &InterruptStackFrame) -> bool {
    frame.code_segment.rpl() == PrivilegeLevel::Ring3
}

fn user_fault(name: &str, frame: &InterruptStackFrame, detail: Arguments) {
    crate::error!(
        "program crashed due to {} at {:#x}: {}",
        name,
        frame.instruction_pointer,
        detail
    );

    tasks::spawn_user("/bin/shell", b"", Some(0)).expect("no shell");
    tasks::exit_current(101);
}
