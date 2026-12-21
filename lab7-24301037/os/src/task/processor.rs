use alloc::sync::Arc;
use crate::sync::UPSafeCell;
use super::{TaskContext, TaskControlBlock, TaskStatus, manager, switch::__switch};

struct Processor {
    current: Option<Arc<TaskControlBlock>>,
    idle: TaskContext,
}
static PROCESSOR: UPSafeCell<Processor> = unsafe {
    UPSafeCell::new(Processor { current: None, idle: TaskContext::zero_init() })
};

pub fn run_tasks() -> ! {
    loop {
        let Some(task) = manager::fetch() else { panic!("empty ready queue"); };
        let next = {
            let mut inner = task.inner.exclusive_access();
            inner.status = TaskStatus::Running;
            &inner.task_cx as *const TaskContext
        };
        let idle = {
            let mut processor = PROCESSOR.exclusive_access();
            processor.current = Some(task);
            &mut processor.idle as *mut TaskContext
        };
        unsafe { __switch(idle, next); }
    }
}
pub fn current() -> Arc<TaskControlBlock> {
    Arc::clone(PROCESSOR.exclusive_access().current.as_ref().unwrap())
}
pub fn take_current() -> Arc<TaskControlBlock> {
    PROCESSOR.exclusive_access().current.take().unwrap()
}
pub fn schedule(context: *mut TaskContext) {
    let idle = {
        let processor = PROCESSOR.exclusive_access();
        &processor.idle as *const TaskContext
    };
    unsafe { __switch(context, idle); }
}
