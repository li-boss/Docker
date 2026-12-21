use alloc::{collections::VecDeque, sync::Arc};
use crate::sync::UPSafeCell;
use super::TaskControlBlock;

static READY: UPSafeCell<VecDeque<Arc<TaskControlBlock>>> =
    unsafe { UPSafeCell::new(VecDeque::new()) };

pub fn add(task: Arc<TaskControlBlock>) { READY.exclusive_access().push_back(task); }
pub fn fetch() -> Option<Arc<TaskControlBlock>> { READY.exclusive_access().pop_front() }
