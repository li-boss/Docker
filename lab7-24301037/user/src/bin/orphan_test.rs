#![no_std]
#![no_main]

#[macro_use]
extern crate user_lib;

use user_lib::{fork, getpid, sleep};

#[no_mangle]
fn main() -> i32 {
    let child = fork();
    if child == 0 {
        sleep(250);
        println!("[orphan_test] orphan pid={} exiting", getpid());
        return 42;
    }
    println!("[orphan_test] parent pid={} leaving child pid={}", getpid(), child);
    0
}
