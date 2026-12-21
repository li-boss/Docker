#![no_std]
#![feature(linkage, alloc_error_handler)]

use buddy_system_allocator::LockedHeap;
#[global_allocator]
static HEAP: LockedHeap = LockedHeap::empty();

#[repr(align(4096))]
struct HeapSpace([u8; 16384]);
static mut HEAP_SPACE: HeapSpace = HeapSpace([0; 16384]);
#[alloc_error_handler]
fn oom(layout: core::alloc::Layout) -> ! { panic!("allocation failed: {:?}", layout); }

#[macro_use]
pub mod console;
mod syscall;
mod lang_items;

pub fn write(fd: usize, buf: &[u8]) -> isize {
    syscall::sys_write(fd, buf)
}

pub fn exit(exit_code: i32) -> isize {
    syscall::sys_exit(exit_code)
}



#[no_mangle]
#[link_section = ".text.entry"]
pub extern "C" fn _start() -> ! {

    unsafe {
        HEAP.lock().init(core::ptr::addr_of_mut!(HEAP_SPACE.0) as usize, 16384);
    }
    exit(main());
    panic!("unreachable after sys_exit!");
}

#[linkage = "weak"]
#[no_mangle]
fn main() -> i32 {
    panic!("Cannot find main!");
}
pub fn yield_() -> isize { syscall::sys_yield() }

pub fn get_time() -> isize { syscall::sys_get_time() }

pub use syscall::{exec, fork, getpid, read};
pub fn waitpid_nohang(pid: isize, status: &mut i32) -> isize { syscall::waitpid(pid, status) }
pub fn waitpid(pid: isize, status: &mut i32) -> isize {
    loop {
        match waitpid_nohang(pid, status) {
            -2 => { yield_(); }
            result => return result,
        }
    }
}
pub fn wait(status: &mut i32) -> isize { waitpid(-1, status) }
pub fn sleep(period_ms: usize) {
    let start = get_time();
    while get_time() - start < period_ms as isize { yield_(); }
}
