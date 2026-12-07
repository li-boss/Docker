use crate::task::{suspend_current_and_run_next, exit_current_and_run_next};

pub fn sys_exit(exit_code: i32) -> ! {
    crate::task::log_current_exit();
    println!("[kernel] Application exited with code {}", exit_code);
    exit_current_and_run_next()
}
pub fn sys_yield() -> isize {
    suspend_current_and_run_next();
    0
}

pub fn sys_get_time() -> isize { crate::timer::get_time_ms() as isize }
