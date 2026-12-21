use crate::{
    loader::get_app_data_by_name,
    mm::{copy_to_user, user_app_name},
    task::{add_task, current_task, current_user_token, exit_current_and_run_next, suspend_current_and_run_next},
};
pub fn sys_exit(code: i32) -> ! { exit_current_and_run_next(code) }
pub fn sys_yield() -> isize { suspend_current_and_run_next(); 0 }
pub fn sys_get_time() -> isize { crate::timer::get_time_ms() as isize }
pub fn sys_getpid() -> isize { current_task().pid() as isize }
pub fn sys_fork() -> isize {
    let child = current_task().fork();
    let pid = child.pid();
    add_task(child);
    pid as isize
}
pub fn sys_exec(addr: usize) -> isize {
    let Some(name) = user_app_name(current_user_token(), addr) else { return -1; };
    let Some(elf) = get_app_data_by_name(&name) else { return -1; };
    current_task().exec(elf);
    0
}
pub fn sys_waitpid(pid: isize, status_addr: usize) -> isize {
    let parent = current_task();
    let token = parent.user_token();
    let mut inner = parent.inner.exclusive_access();
    let matches = |candidate: usize| pid == -1 || Some(candidate) == usize::try_from(pid).ok();
    if !inner.children.iter().any(|child| matches(child.pid())) { return -1; }
    let ready = inner.children.iter().filter(|child| matches(child.pid())).find_map(|child| {
        let state = child.inner.exclusive_access();
        (state.memory.is_none()).then_some((child.pid(), state.exit_code))
    });
    let Some((found_pid, code)) = ready else { return -2; };
    if copy_to_user(token, status_addr, &code.to_ne_bytes()).is_none() { return -1; }
    let index = inner.children.iter().position(|child| child.pid() == found_pid).unwrap();
    let child = inner.children.remove(index);
    drop(inner);
    drop(child);
    found_pid as isize
}
