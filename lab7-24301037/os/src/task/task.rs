use alloc::{sync::{Arc, Weak}, vec::Vec};
use crate::{
    config::TRAP_CONTEXT,
    mm::{MemorySet, KERNEL_SPACE, PhysPageNum, VirtAddr},
    sync::UPSafeCell,
    trap::{TrapContext, trap_handler},
};
use super::{TaskContext, pid::{KernelStack, PidHandle}};

#[derive(Clone, Copy, Eq, PartialEq)]
pub enum TaskStatus { Ready, Running, Zombie }

pub struct TaskControlBlock {
    // Drop the stack before allowing the PID to be reused.
    kernel_stack: KernelStack,
    pid: PidHandle,
    pub inner: UPSafeCell<TaskControlBlockInner>,
}
pub struct TaskControlBlockInner {
    pub task_cx: TaskContext,
    pub status: TaskStatus,
    pub memory: Option<MemorySet>,
    pub trap_ppn: PhysPageNum,
    pub parent: Weak<TaskControlBlock>,
    pub children: Vec<Arc<TaskControlBlock>>,
    pub exit_code: i32,
}
fn trap_page(memory: &MemorySet) -> PhysPageNum {
    memory.translate(VirtAddr::from(TRAP_CONTEXT).into()).unwrap().ppn()
}
impl TaskControlBlock {
    fn with_memory(memory: MemorySet, parent: Weak<Self>) -> Self {
        let pid = PidHandle::new();
        let kernel_stack = KernelStack::new(&pid);
        let trap_ppn = trap_page(&memory);
        let task_cx = TaskContext::goto_trap_return(kernel_stack.top());
        Self {
            pid, kernel_stack,
            inner: unsafe { UPSafeCell::new(TaskControlBlockInner {
                task_cx, trap_ppn, parent, memory: Some(memory),
                status: TaskStatus::Ready, children: Vec::new(), exit_code: 0,
            }) },
        }
    }
    pub fn pid(&self) -> usize { self.pid.value() }
    pub fn user_token(&self) -> usize { self.inner.exclusive_access().memory.as_ref().unwrap().token() }
    pub fn trap_context(&self) -> &'static mut TrapContext {
        self.inner.exclusive_access().trap_ppn.get_mut()
    }
    fn init_trap(&self, sp: usize, entry: usize) {
        *self.trap_context() = TrapContext::app_init_context(
            entry, sp, KERNEL_SPACE.exclusive_access().token(),
            self.kernel_stack.top(), trap_handler as *const () as usize,
        );
    }
    pub fn new(elf: &[u8]) -> Self {
        let (memory, sp, entry) = MemorySet::from_elf(elf);
        let task = Self::with_memory(memory, Weak::new());
        task.init_trap(sp, entry);
        task
    }
    pub fn fork(self: &Arc<Self>) -> Arc<Self> {
        let mut inner = self.inner.exclusive_access();
        let copy = MemorySet::from_existed_user(inner.memory.as_ref().unwrap());
        let child = Arc::new(Self::with_memory(copy, Arc::downgrade(self)));
        let cx = child.trap_context();
        cx.kernel_sp = child.kernel_stack.top();
        cx.x[10] = 0;
        inner.children.push(Arc::clone(&child));
        child
    }
    pub fn exec(&self, elf: &[u8]) {
        let (memory, sp, entry) = MemorySet::from_elf(elf);
        {
            let mut inner = self.inner.exclusive_access();
            inner.trap_ppn = trap_page(&memory);
            inner.memory = Some(memory);
        }
        self.init_trap(sp, entry);
    }
}
