#![no_std]
#![no_main]

#[macro_use]
extern crate user_lib;

extern crate alloc;
use alloc::vec::Vec;
use core::ffi::CStr;
use user_lib::{console::getchar, exec, fork, getpid, waitpid};

#[no_mangle]
fn main() -> i32 {
    println!("Rust user shell (pid={})", getpid());
    let mut line = Vec::with_capacity(64);
    print!(">> ");
    loop {
        match getchar() {
            b'\n' | b'\r' => {
                println!("");
                if line.as_slice() == b"exit" { return 0; }
                if !line.is_empty() {
                    line.push(0);
                    let pid = fork();
                    if pid == 0 {
                        if exec(CStr::from_bytes_with_nul(&line).unwrap()) < 0 {
                            println!("Shell: application not found");
                            return -4;
                        }
                        unreachable!();
                    }
                    let mut code = 0;
                    if pid > 0 && waitpid(pid, &mut code) == pid {
                        println!("Shell: Process {} exited with code {}", pid, code);
                    } else {
                        println!("Shell: could not start or wait for process");
                    }
                    line.clear();
                }
                print!(">> ");
            }
            8 | 127 => {
                if line.pop().is_some() { print!("\x08 \x08"); }
            }
            byte @ b' '..=b'~' if line.len() < 63 => {
                line.push(byte);
                print!("{}", byte as char);
            }
            _ => {}
        }
    }
}
