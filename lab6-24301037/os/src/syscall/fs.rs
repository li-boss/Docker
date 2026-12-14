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
