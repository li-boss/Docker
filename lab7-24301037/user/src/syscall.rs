use core::arch::asm;

const SYSCALL_WRITE: usize = 64;
const SYSCALL_EXIT: usize = 93;

fn syscall(id: usize, args: [usize; 3]) -> isize {
    let ret: isize;
    unsafe {
        asm!("ecall",
            inlateout("a0") args[0] => ret,
            in("a1") args[1],
            in("a2") args[2],
            in("a7") id,
        );
    }
    ret
}

pub fn sys_write(fd: usize, buffer: &[u8]) -> isize {
    syscall(SYSCALL_WRITE, [fd, buffer.as_ptr() as usize, buffer.len()])
}

pub fn sys_exit(exit_code: i32) -> isize {
    syscall(SYSCALL_EXIT, [exit_code as usize, 0, 0])
}
const SYSCALL_YIELD: usize = 124;

pub fn sys_yield() -> isize {
    syscall(SYSCALL_YIELD, [0, 0, 0])
}

const SYSCALL_GET_TIME: usize = 169;

pub fn sys_get_time() -> isize {
    syscall(SYSCALL_GET_TIME, [0, 0, 0])
}

pub fn read(fd: usize, buf: &mut [u8]) -> isize {
    syscall(63, [fd, buf.as_mut_ptr() as usize, buf.len()])
}
pub fn getpid() -> isize { syscall(172, [0; 3]) }
pub fn fork() -> isize { syscall(220, [0; 3]) }
pub fn exec(path: &core::ffi::CStr) -> isize { syscall(221, [path.as_ptr() as usize, 0, 0]) }
pub fn waitpid(pid: isize, status: &mut i32) -> isize {
    syscall(260, [pid as usize, status as *mut i32 as usize, 0])
}
