use crate::mm::translated_byte_buffer;
use crate::task::current_user_token;

pub fn sys_write(fd: usize, buf: *const u8, len: usize) -> isize {
    if fd != 1 { return -1; }
    let Some(parts) = translated_byte_buffer(current_user_token(), buf, len) else {
        return -1;
    };
    for part in parts {
        for &byte in part {
            crate::sbi::console_putchar(byte as usize);
        }
    }
    len as isize
}

pub fn sys_read(fd: usize, addr: usize, len: usize) -> isize {
    if fd != 0 || len != 1 { return -1; }
    loop {
        let byte = crate::sbi::console_getchar();
        if byte == usize::MAX || byte == 0 {
            crate::task::suspend_current_and_run_next();
        } else {
            return if crate::mm::copy_to_user(current_user_token(), addr, &[byte as u8]).is_some() {
                1
            } else { -1 };
        }
    }
}
