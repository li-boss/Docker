mod context;
pub use context::TrapContext;

use core::arch::global_asm;
use riscv::register::{
    stvec::{self, TrapMode},
    scause::{self, Trap, Exception, Interrupt},
    stval, sie,
};
use crate::{
    task::{exit_current_and_run_next, suspend_current_and_run_next, record_timer_interrupt},
    syscall::syscall, timer::set_next_trigger,
};
global_asm!(include_str!("trap.S"));

pub fn init() {
    extern "C" { fn __alltraps(); }
    unsafe { stvec::write(__alltraps as *const () as usize, TrapMode::Direct); }
}

pub fn enable_timer_interrupt() {
    unsafe { sie::set_stimer(); }
}

#[no_mangle]
pub extern "C" fn trap_handler(cx: &mut TrapContext) -> &mut TrapContext {
    let cause = scause::read().cause();
    let value = stval::read();
    match cause {
        Trap::Exception(Exception::UserEnvCall) => {
            cx.sepc += 4;
            cx.x[10] = syscall(cx.x[17], [cx.x[10], cx.x[11], cx.x[12]]) as usize;
        }
        Trap::Exception(Exception::StoreFault) |
        Trap::Exception(Exception::StorePageFault) => {
            println!("[kernel] {:?}: stval={:#x}, sepc={:#x}", cause, value, cx.sepc);
            exit_current_and_run_next();
        }
        Trap::Exception(Exception::IllegalInstruction) => {
            println!("[kernel] {:?}: stval={:#x}, sepc={:#x}", cause, value, cx.sepc);
            println!("[kernel] IllegalInstruction in application, core dumped.");
            exit_current_and_run_next();
        }
        Trap::Interrupt(Interrupt::SupervisorTimer) => {
            set_next_trigger();
            record_timer_interrupt(cx.sepc);
            suspend_current_and_run_next();
        }
        _ => panic!("Unsupported trap {:?}, stval = {:#x}, sepc = {:#x}!", cause, value, cx.sepc),
    }
    cx
}
