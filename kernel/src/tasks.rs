use core::sync::atomic::{AtomicUsize, Ordering};

use alloc::{string::String, vec::Vec};
use spin::Mutex;
use x86_64::VirtAddr;

use crate::{arch::instructions::without_interrupts, memory::vmm};

pub enum TaskState {
    Ready,
    Blocked,
    Sleeping { until: u64 },
    Dead,
}

pub struct Task {
    pub id: u64,
    pub name: String,
    pub state: TaskState,
    rsp: u64,
}

pub static TASKS: Mutex<Vec<Task>> = Mutex::new(Vec::new());
pub static CURRENT: AtomicUsize = AtomicUsize::new(0);

pub fn init() {
    without_interrupts(|| {
        let mut tasks = TASKS.lock();

        tasks.push(Task {
            id: 0,
            name: String::from("boot"),
            state: TaskState::Ready,
            rsp: 0,
        });
    });

    spawn("idle".into(), || {
        loop {
            crate::info!("idle");
            crate::arch::instructions::enable_and_hlt();
        }
    });

    crate::info!("idle task started");
}

pub fn spawn(name: String, entry: fn()) {
    let stack = vmm::alloc_kernel_stack(16);
    let rsp = prepare_stack(stack, entry);

    without_interrupts(|| {
        let mut tasks = TASKS.lock();
        let id = tasks.len() as u64;

        tasks.push(Task {
            id,
            name,
            state: TaskState::Ready,
            rsp,
        });
    });
}

fn prepare_stack(top: VirtAddr, entry: fn()) -> u64 {
    let top = top.as_u64();
    let frame: [u64; 9] = [
        0,
        0,
        0,
        0,
        0,
        0,
        task_entry as u64,
        entry as u64,
        task_exit as u64,
    ];

    let rsp = top - (frame.len() * 8) as u64;
    unsafe {
        core::ptr::copy_nonoverlapping(frame.as_ptr(), rsp as *mut u64, frame.len());
    }

    rsp
}

#[unsafe(naked)]
unsafe extern "C" fn task_entry() {
    core::arch::naked_asm!("sti", "ret");
}

pub fn task_exit() -> ! {
    without_interrupts(|| {
        let mut tasks = TASKS.lock();
        let current = CURRENT.load(Ordering::Relaxed);

        tasks[current].state = TaskState::Dead;
    });

    yield_now();

    unreachable!();
}

pub fn schedule() {
    let mut tasks = TASKS.lock();

    if tasks.len() < 2 {
        return;
    }

    let current = CURRENT.load(Ordering::Relaxed);

    let mut next = None;

    for i in 1..=tasks.len() {
        let i = (current + i) % tasks.len();

        if i == 1 {
            continue;
        }

        if let TaskState::Ready = tasks[i].state {
            next = Some(i);
            break;
        }

        if let TaskState::Sleeping { until } = tasks[i].state {
            if crate::time::now_ms() >= until {
                tasks[i].state = TaskState::Ready;
                next = Some(i);
                break;
            }
        }
    }

    let next = next.unwrap_or(1);

    if next != current {
        CURRENT.store(next, Ordering::Relaxed);

        let old_rsp = &mut tasks[current].rsp as *mut u64;
        let new_rsp = tasks[next].rsp;

        drop(tasks);

        unsafe {
            switch(old_rsp, new_rsp);
        }
    }
}

#[unsafe(naked)]
#[rustfmt::skip]
unsafe extern "C" fn switch(old_rsp: *mut u64, new_rsp: u64) {
    core::arch::naked_asm!(
        "push rbp", "push rbx", "push r12", "push r13", "push r14", "push r15",
        "mov [rdi], rsp",
        "mov rsp, rsi",
        "pop r15", "pop r14", "pop r13", "pop r12", "pop rbx", "pop rbp",
        "ret",
    );
}

pub fn yield_now() {
    without_interrupts(|| {
        schedule();
    })
}
