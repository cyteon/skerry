use core::sync::atomic::{AtomicU64, AtomicUsize, Ordering};

use alloc::{string::String, vec::Vec};
use spin::Mutex;
use x86_64::{PhysAddr, VirtAddr};

use crate::{
    arch::{gdt, instructions::without_interrupts, paging, usermode},
    elf::{self, USER_STACK_PAGES, USER_STACK_TOP},
    fs,
    lib::fds,
    memory::{
        phys_to_virt,
        pmm::{self, PAGE_SIZE},
        vmm,
    },
};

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
    cr3: PhysAddr,
    kernel_stack_top: Option<VirtAddr>,
    start: Option<UserStart>,
}

#[derive(Clone, Copy)]
struct UserStart {
    entry: u64,
    rsp: u64,
    args_ptr: u64,
    args_len: u64,
}

pub static TASKS: Mutex<Vec<Task>> = Mutex::new(Vec::new());
pub static CURRENT: AtomicUsize = AtomicUsize::new(0);

pub fn init(boot_kernel_stack: VirtAddr) {
    without_interrupts(|| {
        let mut tasks = TASKS.lock();

        tasks.push(Task {
            id: 0,
            name: String::from("boot"),
            state: TaskState::Ready,
            rsp: 0,
            cr3: vmm::kernel_root(),
            kernel_stack_top: Some(boot_kernel_stack),
            start: None,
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

    let root = vmm::new_addr_space();

    without_interrupts(|| {
        let mut tasks = TASKS.lock();
        let id = tasks.len() as u64;

        tasks.push(Task {
            id,
            name,
            state: TaskState::Ready,
            rsp,
            cr3: root,
            kernel_stack_top: Some(stack),
            start: None,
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

        if let Some(top) = tasks[next].kernel_stack_top {
            gdt::set_kernel_stack(top);
        }

        if tasks[current].cr3 != tasks[next].cr3 {
            paging::activate(tasks[next].cr3);
        }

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

pub fn spawn_user(path: &str, args: &[u8]) -> Result<(), i64> {
    let fs = fs::FS.lock();
    let ino = fs.lookup(path).map_err(|_| skerry_abi::ERR_NOT_FOUND)?;
    let elf = fs.data(ino).map_err(|_| skerry_abi::ERR_INVALID)?;

    let root = vmm::new_addr_space();
    let (entry, end) = elf::load(elf, root).map_err(|_| skerry_abi::ERR_INVALID)?;
    drop(fs);

    let (user_rsp, args_ptr) = map_stack(root, args);

    set_heap(end);
    fds::reset();

    let kernel_stack = vmm::alloc_kernel_stack(16);
    let rsp = prepare_stack(kernel_stack, user_task_entry);

    without_interrupts(|| {
        let mut tasks = TASKS.lock();
        let id = tasks.len() as u64;

        tasks.push(Task {
            id,
            name: path.into(),
            state: TaskState::Ready,
            rsp,
            cr3: root,
            kernel_stack_top: Some(kernel_stack),
            start: Some(UserStart {
                entry: entry.as_u64(),
                rsp: user_rsp,
                args_ptr,
                args_len: args.len() as u64,
            }),
        });
    });

    Ok(())
}

fn user_task_entry() {
    let start = without_interrupts(|| {
        let tasks = TASKS.lock();
        let current = CURRENT.load(Ordering::Relaxed);

        tasks[current].start.unwrap()
    });

    usermode::enter(start.entry, start.rsp, start.args_ptr, start.args_len);
}

pub fn exit_current() -> ! {
    without_interrupts(|| {
        let mut tasks = TASKS.lock();
        let current = CURRENT.load(Ordering::Relaxed);

        tasks[current].state = TaskState::Dead;
    });

    yield_now();
    unreachable!();
}

static HEAP_START: AtomicU64 = AtomicU64::new(0);
static HEAP_END: AtomicU64 = AtomicU64::new(0);
const HEAP_MAX: u64 = 32 * 1024 * 1024;

fn set_heap(start: u64) {
    let start = (start + PAGE_SIZE - 1) & !(PAGE_SIZE - 1);
    HEAP_START.store(start, Ordering::Relaxed);
    HEAP_END.store(start, Ordering::Relaxed);
}

pub fn sbrk(increment: u64) -> i64 {
    let start = HEAP_START.load(Ordering::Relaxed);
    let old_end = HEAP_END.load(Ordering::Relaxed);

    let increment = (increment + PAGE_SIZE - 1) & !(PAGE_SIZE - 1);
    let new_end = old_end + increment;

    if new_end > start + HEAP_MAX {
        return skerry_abi::ERR_NO_MEM;
    }

    let root = vmm::current_root();
    let mut page = old_end;

    while page < new_end {
        let frame = pmm::alloc_frame_zeroed().expect("no frame for heap");

        paging::map_page(
            root,
            VirtAddr::new(page),
            frame,
            paging::WRITABLE | paging::NO_EXECUTE | paging::USER_ACCESSIBLE,
        )
        .expect("failed to map heap page");

        page += PAGE_SIZE;
    }

    HEAP_END.store(new_end, Ordering::Relaxed);
    old_end as i64
}

fn map_stack(root: PhysAddr, args: &[u8]) -> (u64, u64) {
    let mut args_frame = PhysAddr::new(0);
    for i in 1..=USER_STACK_PAGES {
        let frame = pmm::alloc_frame_zeroed().expect("no frame for user stack");

        paging::map_page(
            root,
            VirtAddr::new(USER_STACK_TOP - i * PAGE_SIZE),
            frame,
            paging::WRITABLE | paging::NO_EXECUTE | paging::USER_ACCESSIBLE,
        )
        .expect("failed to map user stack page");

        if i == 1 {
            args_frame = frame;
        }
    }

    let args_ptr = USER_STACK_TOP - args.len() as u64;

    unsafe {
        let dst = phys_to_virt(args_frame)
            .as_mut_ptr::<u8>()
            .add(PAGE_SIZE as usize - args.len());

        core::ptr::copy_nonoverlapping(args.as_ptr(), dst, args.len());
    }

    (args_ptr & !0xF, args_ptr)
}
