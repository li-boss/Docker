mod context;
mod manager;
mod pid;
mod processor;
mod switch;
mod task;

use alloc::sync::Arc;
use lazy_static::lazy_static;
use crate::{loader::get_app_data_by_name, trap::TrapContext};
use task::{TaskControlBlock, TaskStatus};
use context::TaskContext;
pub use processor::{current as current_task, run_tasks};
pub use manager::add as add_task;

lazy_static! {
    static ref INITPROC: Arc<TaskControlBlock> =
        Arc::new(TaskControlBlock::new(get_app_data_by_name("initproc").expect("initproc ELF")));
}
pub fn add_initproc() { add_task(Arc::clone(&INITPROC)); }
pub fn current_user_token() -> usize { current_task().user_token() }
pub fn current_trap_cx() -> &'static mut TrapContext { current_task().trap_context() }

pub fn suspend_current_and_run_next() {
    let task = processor::take_current();
    let context = {
        let mut inner = task.inner.exclusive_access();
        inner.status = TaskStatus::Ready;
        &mut inner.task_cx as *mut TaskContext
    };
    add_task(task);
    processor::schedule(context);
}

pub fn exit_current_and_run_next(exit_code: i32) -> ! {
    let task = processor::take_current();
    if task.pid() == INITPROC.pid() {
        println!("[kernel] initproc exited with code {}", exit_code);
        crate::sbi::shutdown();
    }
    {
        let mut inner = task.inner.exclusive_access();
        inner.status = TaskStatus::Zombie;
        inner.exit_code = exit_code;
        let mut init = INITPROC.inner.exclusive_access();
        for child in inner.children.drain(..) {
            child.inner.exclusive_access().parent = Arc::downgrade(&INITPROC);
            init.children.push(child);
        }
        // We already run on the kernel page table and kernel stack.
        inner.memory.take();
    }
    drop(task);
    let mut discarded = TaskContext::zero_init();
    processor::schedule(&mut discarded);
    unreachable!("zombie scheduled");
}
