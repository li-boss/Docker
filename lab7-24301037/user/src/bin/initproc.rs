#![no_std]
#![no_main]

#[macro_use]
extern crate user_lib;

use user_lib::{exec, fork, getpid, wait, yield_};

#[no_mangle]
fn main() -> i32 {
    println!("[initproc] pid={}", getpid());
    let shell = fork();
    if shell == 0 { return exec(c"user_shell") as i32; }
    if shell < 0 { return -1; }
    loop {
        let mut code = 0;
        let child = wait(&mut code);
        if child < 0 { yield_(); continue; }
        println!("[initproc] reaped pid={}, exit_code={}", child, code);
        if child == shell { return code; }
    }
}
