mod context;
mod switch;
mod task;

use core::cell::RefCell;
use lazy_static::lazy_static;
use crate::{config::MAX_APP_NUM, loader::{get_num_app, init_app_cx}};
use switch::__switch;
use task::{TaskControlBlock, TaskStatus};
pub use context::TaskContext;

pub struct TaskManager { num_app: usize, inner: RefCell<TaskManagerInner> }
struct TaskManagerInner {
    tasks: [TaskControlBlock; MAX_APP_NUM],
    current_task: usize,
}
// Single hart, with interrupts disabled. RefCell borrows never cross __switch.
unsafe impl Sync for TaskManager {}

lazy_static! {
    static ref TASK_MANAGER: TaskManager = {
        let num_app = get_num_app();
        assert!(num_app > 0 && num_app <= MAX_APP_NUM);
        let mut tasks = [TaskControlBlock { task_cx_ptr: 0, task_status: TaskStatus::UnInit }; MAX_APP_NUM];
        for i in 0..num_app {
            tasks[i].task_cx_ptr = init_app_cx(i) as usize;
            tasks[i].task_status = TaskStatus::Ready;
        }
        TaskManager { num_app, inner: RefCell::new(TaskManagerInner { tasks, current_task: 0 }) }
    };
}

impl TaskManager {
    fn run_first_task(&self) -> ! {
        let next_ptr = {
            let mut inner = self.inner.borrow_mut();
            inner.tasks[0].task_status = TaskStatus::Running;
            inner.tasks[0].get_task_cx_ptr2()
        };
        let mut unused = 0usize;
        println!("[kernel] first task = 0");
        unsafe { __switch(&mut unused, next_ptr); }
        panic!("Unreachable in run_first_task!");
    }

    fn mark_current(&self, status: TaskStatus) {
        let mut inner = self.inner.borrow_mut();
        let current = inner.current_task;
        inner.tasks[current].task_status = status;
    }

    fn find_next_task(&self) -> Option<usize> {
        let inner = self.inner.borrow();
        let current = inner.current_task;
        (current + 1..current + self.num_app + 1)
            .map(|id| id % self.num_app)
            .find(|id| inner.tasks[*id].task_status == TaskStatus::Ready)
    }

    fn run_next_task(&self) {
        if let Some(next) = self.find_next_task() {
            let (current_ptr, next_ptr) = {
                let mut inner = self.inner.borrow_mut();
                let current = inner.current_task;
                inner.tasks[next].task_status = TaskStatus::Running;
                inner.current_task = next;
                let current_ptr = inner.tasks[current].get_task_cx_ptr2();
                let next_ptr = inner.tasks[next].get_task_cx_ptr2();
                (current_ptr, next_ptr)
            };
            unsafe { __switch(current_ptr, next_ptr); }
        } else {
            panic!("All applications completed!");
        }
    }
}

pub fn run_first_task() -> ! { TASK_MANAGER.run_first_task() }
pub fn suspend_current_and_run_next() {
    TASK_MANAGER.mark_current(TaskStatus::Ready);
    TASK_MANAGER.run_next_task();
}
pub fn exit_current_and_run_next() -> ! {
    TASK_MANAGER.mark_current(TaskStatus::Exited);
    TASK_MANAGER.run_next_task();
    panic!("Exited task was resumed!");
}
