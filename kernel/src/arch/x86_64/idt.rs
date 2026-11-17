use spin::LazyLock;
use x86_64::structures::idt::{InterruptDescriptorTable, InterruptStackFrame, PageFaultErrorCode};

use crate::arch::interrupts;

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
        idt.double_fault
            .set_handler_fn(double_fault_handler)
            .set_stack_index(crate::arch::gdt::DOUBLE_FAULT_IST_INDEX);
    }

    idt
});

extern "x86-interrupt" fn breakpoint_handler(stack_frame: InterruptStackFrame) {
    crate::serial_println!();
    crate::serial_println!(
        "[{}BREAKPOINT{}]",
        crate::lib::log::ERROR,
        crate::lib::log::RESET,
    );

    crate::serial_println!("{:#?}\n", stack_frame);
}

extern "x86-interrupt" fn page_fault_handler(
    stack_frame: InterruptStackFrame,
    error_code: PageFaultErrorCode,
) {
    use x86_64::registers::control::Cr2;

    crate::serial_println!();
    crate::serial_println!(
        "[{}PAGE FAULT{}] at {:?}, error code: {:?}",
        crate::lib::log::ERROR,
        crate::lib::log::RESET,
        Cr2::read(),
        error_code
    );

    crate::serial_println!("{:#?}\n", stack_frame);

    crate::hlt();
}

extern "x86-interrupt" fn general_protection_fault_handler(
    stack_frame: InterruptStackFrame,
    error_code: u64,
) {
    crate::serial_println!();
    crate::serial_println!(
        "[{}GENERAL PROTECTION FAULT{}] error code: {}",
        crate::lib::log::ERROR,
        crate::lib::log::RESET,
        error_code
    );

    crate::serial_println!("{:#?}\n", stack_frame);

    crate::hlt();
}

extern "x86-interrupt" fn invalid_opcode_handler(stack_frame: InterruptStackFrame) {
    crate::serial_println!();
    crate::serial_println!(
        "[{}INVALID OPCODE{}]",
        crate::lib::log::ERROR,
        crate::lib::log::RESET,
    );

    crate::serial_println!("{:#?}\n", stack_frame);

    crate::hlt();
}

extern "x86-interrupt" fn divide_error_handler(stack_frame: InterruptStackFrame) {
    crate::serial_println!();
    crate::serial_println!(
        "[{}DIVIDE ERROR{}]",
        crate::lib::log::ERROR,
        crate::lib::log::RESET,
    );

    crate::serial_println!("{:#?}\n", stack_frame);

    crate::hlt();
}

extern "x86-interrupt" fn stack_segment_fault_handler(
    stack_frame: InterruptStackFrame,
    error_code: u64,
) {
    crate::serial_println!();
    crate::serial_println!(
        "[{}STACK SEGMENT FAULT{}] error code: {}",
        crate::lib::log::ERROR,
        crate::lib::log::RESET,
        error_code
    );

    crate::serial_println!("{:#?}\n", stack_frame);

    crate::hlt();
}

extern "x86-interrupt" fn segment_not_present_handler(
    stack_frame: InterruptStackFrame,
    error_code: u64,
) {
    crate::serial_println!();
    crate::serial_println!(
        "[{}SEGMENT NOT PRESENT{}] error code: {}",
        crate::lib::log::ERROR,
        crate::lib::log::RESET,
        error_code
    );

    crate::serial_println!("{:#?}\n", stack_frame);

    crate::hlt();
}

extern "x86-interrupt" fn double_fault_handler(
    stack_frame: InterruptStackFrame,
    error_code: u64,
) -> ! {
    crate::serial_println!();
    crate::serial_println!(
        "[{}DOUBLE FAULT{}] error code: {}",
        crate::lib::log::ERROR,
        crate::lib::log::RESET,
        error_code
    );

    crate::serial_println!("{:#?}\n", stack_frame);

    crate::hlt();
}

pub fn init() {
    IDT.load();
    crate::info!("idt initialized");
}
