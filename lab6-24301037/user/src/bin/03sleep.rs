#![no_std]
#![no_main]

#[macro_use]
extern crate user_lib;
use user_lib::{get_time, yield_};

#[no_mangle]
fn main() -> i32 {
    let current_timer = get_time();
    let wait_for = current_timer + 3000;
    println!("sleep start_ms={}", current_timer);
    while get_time() < wait_for {
        yield_();
    }
    println!("sleep elapsed_ms={}", get_time() - current_timer);
    println!("Test sleep OK!");
    0
}
