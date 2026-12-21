use alloc::vec::Vec;
use crate::{config::kernel_stack_position, mm::{KERNEL_SPACE, MapPermission, VirtAddr}, sync::UPSafeCell};

struct PidAllocator {
    next: usize,
    recycled: Vec<usize>,
}
static PIDS: UPSafeCell<PidAllocator> = unsafe {
    UPSafeCell::new(PidAllocator { next: 0, recycled: Vec::new() })
};
pub struct PidHandle(usize);
impl PidHandle {
    pub fn new() -> Self {
        let mut pids = PIDS.exclusive_access();
        if let Some(pid) = pids.recycled.pop() { return Self(pid); }
        let pid = pids.next;
        pids.next += 1;
        Self(pid)
    }
    pub fn value(&self) -> usize { self.0 }
}
impl Drop for PidHandle {
    fn drop(&mut self) { PIDS.exclusive_access().recycled.push(self.0); }
}

pub struct KernelStack(usize);
impl KernelStack {
    pub fn new(pid: &PidHandle) -> Self {
        let stack = Self(pid.value());
        let (bottom, top) = kernel_stack_position(stack.0);
        KERNEL_SPACE.exclusive_access().insert_framed_area(
            bottom.into(), top.into(), MapPermission::R | MapPermission::W,
        );
        stack
    }
    pub fn top(&self) -> usize { kernel_stack_position(self.0).1 }
}
impl Drop for KernelStack {
    fn drop(&mut self) {
        let (bottom, _) = kernel_stack_position(self.0);
        KERNEL_SPACE.exclusive_access().remove_area_with_start_vpn(VirtAddr::from(bottom).into());
    }
}
