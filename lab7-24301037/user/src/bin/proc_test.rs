#![no_std]
#![no_main]

#[macro_use]
extern crate user_lib;

use user_lib::{exec, fork, getpid, sleep, waitpid, waitpid_nohang};

#[no_mangle]
fn main() -> i32 {
    let parent = getpid();
    let mut private = [37u8];
    let pid = fork();
    if pid == 0 {
        private[0] = 99;
        println!("[proc_test] child pid={}, fork returned 0, data={}", getpid(), private[0]);
        sleep(150);
        assert_eq!(exec(c"hello"), -1, "successful exec cannot return here");
        return 1;
    }
    assert!(pid > 0 && pid != parent);
    println!("[proc_test] parent pid={}, fork returned child pid={}", parent, pid);
    let mut code = 0;
    let first = waitpid_nohang(pid, &mut code);
    assert_eq!(first, -2);
    println!("[proc_test] pending waitpid={}", first);
    assert_eq!(waitpid(pid, &mut code), pid);
    assert_eq!(code, 7);
    assert_eq!(private[0], 37);
    assert_eq!(waitpid(pid, &mut code), -1);
    println!("[proc_test] reaped pid={}, code={}, parent_data=37", pid, code);
    let reused = fork();
    if reused == 0 { return 0; }
    assert_eq!(reused, pid);
    assert_eq!(waitpid(reused, &mut code), reused);
    assert_eq!(code, 0);
    println!("[proc_test] reused pid={}", reused);
    println!("proc_test PASS");
    0
}
