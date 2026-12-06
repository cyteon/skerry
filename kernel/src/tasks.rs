use core::sync::atomic::{AtomicUsize, Ordering};

use alloc::{string::String, vec::Vec};
use spin::Mutex;
use x86_64::{PhysAddr, VirtAddr};

use crate::{
    arch::{gdt, instructions::without_interrupts, paging, usermode},
    drivers::framebuffer,
    elf::{self, USER_STACK_PAGES, USER_STACK_TOP},
    fs,
    lib::fds,
    memory::{
        heap::HEAP_START,
        phys_to_virt,
        pmm::{self, PAGE_SIZE},
        vmm,
    },
    time,
};

#[derive(Clone)]
pub enum TaskState {
    Ready,
    Blocked,
    Sleeping { until: u64 },
    Dead,
    Zombie { exit_code: u64 },
}

#[derive(Clone)]
pub struct Task {
    pub id: u64,
    pub name: String,
    pub state: TaskState,
    pub fds: [Option<fds::Fd>; 16],
    pub cwd: String,
    rsp: u64,
    cr3: PhysAddr,
    kernel_stack_top: Option<VirtAddr>,
    start: Option<UserStart>,
    heap_start: u64,
    heap_end: u64,
    parent: Option<u64>,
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
            fds: [None; 16],
            cwd: String::from("/"),
            rsp: 0,
            cr3: vmm::kernel_root(),
            kernel_stack_top: Some(boot_kernel_stack),
            start: None,
            heap_start: HEAP_START,
            heap_end: HEAP_START + HEAP_MAX,
            parent: None,
        });
    });

    spawn("idle".into(), None, || {
        loop {
            crate::arch::instructions::enable_and_hlt();
        }
    });

    crate::info!("idle task started");
}

pub fn spawn(name: String, parent: Option<u64>, entry: fn()) {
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
            fds: [None; 16],
            cwd: String::from("/"),
            rsp,
            cr3: root,
            kernel_stack_top: Some(stack),
            start: None,
            heap_start: 0,
            heap_end: 0,
            parent,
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

pub fn spawn_user(path: &str, args: &[u8], parent: Option<u64>) -> Result<i64, i64> {
    let fs = fs::FS.lock();
    let ino = fs.lookup(path).map_err(|_| skerry_abi::ERR_NOT_FOUND)?;
    let elf = fs.data(ino).map_err(|_| skerry_abi::ERR_INVALID)?;

    let root = vmm::new_addr_space();
    let (entry, end) = elf::load(elf, root).map_err(|_| skerry_abi::ERR_INVALID)?;
    drop(fs);

    let (user_rsp, args_ptr) = map_stack(root, args);

    let fds = fds::new();

    let kernel_stack = vmm::alloc_kernel_stack(16);
    let rsp = prepare_stack(kernel_stack, user_task_entry);

    let heap_start = (end + PAGE_SIZE - 1) & !(PAGE_SIZE - 1);

    let cwd = with_current(|task| task.cwd.clone());

    without_interrupts(|| {
        let mut tasks = TASKS.lock();
        let id = tasks.len() as u64;

        tasks.push(Task {
            id,
            name: path.into(),
            state: TaskState::Ready,
            fds,
            cwd,
            rsp,
            cr3: root,
            kernel_stack_top: Some(kernel_stack),
            heap_start: heap_start,
            heap_end: heap_start,
            parent,
            start: Some(UserStart {
                entry: entry.as_u64(),
                rsp: user_rsp,
                args_ptr,
                args_len: args.len() as u64,
            }),
        });

        Ok(id as i64)
    })
}

fn user_task_entry() {
    let start = with_current(|task| task.start.unwrap());

    usermode::enter(start.entry, start.rsp, start.args_ptr, start.args_len);
}

pub fn exit_current(code: u64) -> ! {
    without_interrupts(|| {
        let mut tasks = TASKS.lock();
        let current = CURRENT.load(Ordering::Relaxed);

        if let Some(parent) = tasks[current].parent {
            if let Some(blocked_parent) = tasks
                .iter_mut()
                .find(|t| t.id == parent && matches!(t.state, TaskState::Blocked))
            {
                blocked_parent.state = TaskState::Ready;
            }

            tasks[current].state = TaskState::Zombie { exit_code: code };
        } else {
            tasks[current].state = TaskState::Dead;
        }

        if framebuffer::release(current) {
            framebuffer::clear();
        }
    });

    yield_now();
    unreachable!();
}

const HEAP_MAX: u64 = 32 * 1024 * 1024;

pub fn sbrk(increment: u64) -> i64 {
    without_interrupts(|| {
        let mut tasks = TASKS.lock();
        let current = CURRENT.load(Ordering::Relaxed);
        let task = &mut tasks[current];

        let increment = (increment + PAGE_SIZE - 1) & !(PAGE_SIZE - 1);
        let new_end = task.heap_end + increment;

        if new_end > task.heap_start + HEAP_MAX {
            return skerry_abi::ERR_NO_MEM;
        }

        let root = vmm::current_root();
        let mut page = task.heap_end;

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

        let old_end = task.heap_end as i64;
        task.heap_end = new_end;

        old_end
    })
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

pub fn sleep(ms: u64) {
    let until = time::now_ms() + ms;

    with_current(|task| {
        task.state = TaskState::Sleeping { until };
    });

    yield_now();
}

pub fn with_current<F, R>(f: F) -> R
where
    F: FnOnce(&mut Task) -> R,
{
    without_interrupts(|| {
        let mut tasks = TASKS.lock();
        let current = CURRENT.load(Ordering::Relaxed);

        f(&mut tasks[current])
    })
}

pub fn get_current() -> Option<Task> {
    without_interrupts(|| {
        let tasks = TASKS.lock();
        let current = CURRENT.load(Ordering::Relaxed);

        tasks.get(current).cloned()
    })
}

pub fn wait(id: u64) -> i64 {
    loop {
        let result = without_interrupts(|| {
            let mut tasks = TASKS.lock();
            let current = CURRENT.load(Ordering::Relaxed);

            let Some(child) = tasks.get_mut(id as usize) else {
                return Some(skerry_abi::ERR_NOT_FOUND);
            };

            if child.parent != Some(current as u64) {
                return Some(skerry_abi::ERR_INVALID);
            }

            match child.state {
                TaskState::Zombie { exit_code } => {
                    child.state = TaskState::Dead;
                    return Some(exit_code as i64);
                }

                TaskState::Dead => {
                    return Some(skerry_abi::ERR_INVALID);
                }

                _ => {}
            }

            tasks[current].state = TaskState::Blocked;
            drop(tasks);
            schedule();

            None
        });

        if let Some(code) = result {
            return code;
        }
    }
}

pub fn block_current() {
    with_current(|task| {
        task.state = TaskState::Blocked;
    });
}

pub fn current() -> u64 {
    with_current(|task| task.id)
}

pub fn wake(id: usize) {
    without_interrupts(|| {
        let mut tasks = TASKS.lock();

        if matches!(tasks[id].state, TaskState::Blocked) {
            tasks[id].state = TaskState::Ready;
        }
    });
}
