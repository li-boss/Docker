mod context;
pub use context::TrapContext;

use core::arch::global_asm;
use riscv::register::{
    stvec::{self, TrapMode},
    scause::{self, Trap, Exception, Interrupt},
    stval, sie,
};
use crate::{
    task::{exit_current_and_run_next, suspend_current_and_run_next},
    syscall::syscall, timer::set_next_trigger,
};
global_asm!(include_str!("trap.S"));

use core::arch::asm;
pub fn enable_timer_interrupt(){unsafe{sie::set_stimer();}}
use crate::task::{
    current_user_token,
    current_trap_cx,
};


use crate::config::{TRAP_CONTEXT, TRAMPOLINE};


pub fn init() {
    set_kernel_trap_entry();
}

fn set_kernel_trap_entry() {
    unsafe {
        stvec::write(trap_from_kernel as *const () as usize, TrapMode::Direct);
    }
}

fn set_user_trap_entry() {
    unsafe {
        stvec::write(TRAMPOLINE as *const () as usize, TrapMode::Direct);
    }
}

#[no_mangle]
pub fn trap_handler() -> ! {
    set_kernel_trap_entry();
    let scause = scause::read();
    let stval = stval::read();
    match scause.cause() {
        Trap::Exception(Exception::UserEnvCall) => {
            let (id, args) = {
                let cx = current_trap_cx();
                cx.sepc += 4;
                (cx.x[17], [cx.x[10], cx.x[11], cx.x[12]])
            };
            let result = syscall(id, args);
            // exec may have replaced the page that held the old trap frame.
            current_trap_cx().x[10] = result as usize;
        }
        Trap::Exception(Exception::StoreFault | Exception::StorePageFault |
                        Exception::LoadFault | Exception::LoadPageFault |
                        Exception::InstructionFault | Exception::InstructionPageFault) => {
            println!("[kernel] User memory fault at {:#x}", stval);
            exit_current_and_run_next(-2);
        }
        Trap::Exception(Exception::IllegalInstruction) => {
            println!("[kernel] IllegalInstruction in application, core dumped.");
            exit_current_and_run_next(-3);
        }
        Trap::Interrupt(Interrupt::SupervisorTimer) => {
            use core::sync::atomic::{AtomicBool, Ordering};
            static SEEN: AtomicBool = AtomicBool::new(false);
            if !SEEN.swap(true, Ordering::Relaxed) {
                println!("[timer] first user preemption");
            }
            set_next_trigger();
            suspend_current_and_run_next();
        }
        _ => {
            panic!("Unsupported trap {:?}, stval = {:#x}!", scause.cause(), stval);
        }
    }
    trap_return();
}

#[no_mangle]
pub fn trap_return() -> ! {
    set_user_trap_entry();
    let trap_cx_ptr = TRAP_CONTEXT;
    let user_satp = current_user_token();
    extern "C" {
        fn __alltraps();
        fn __restore();
    }
    let restore_va = __restore as *const () as usize - __alltraps as *const () as usize + TRAMPOLINE;
    unsafe {
        asm!(
            "fence.i",
            "jr {restore_va}",
            restore_va = in(reg) restore_va,
            in("a0") trap_cx_ptr,
            in("a1") user_satp,
            options(noreturn)
        );
    }
}

#[no_mangle]
pub fn trap_from_kernel() -> ! {
    panic!("a trap from kernel!");
}
