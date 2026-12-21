use core::fmt::{self, Write};
use crate::write;

const STDOUT: usize = 1;
// Each print is sent in one syscall, keeping multi-task log lines intact.
struct Stdout { buffer: [u8; 256], len: usize }

impl Write for Stdout {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        let end = self.len + s.len();
        if end > self.buffer.len() { return Err(fmt::Error); }
        self.buffer[self.len..end].copy_from_slice(s.as_bytes());
        self.len = end;
        Ok(())
    }
}

pub fn print(args: fmt::Arguments) {
    let mut stdout = Stdout { buffer: [0; 256], len: 0 };
    stdout.write_fmt(args).unwrap();
    write(STDOUT, &stdout.buffer[..stdout.len]);
}

#[macro_export]
macro_rules! print {
    ($fmt:literal $(, $($arg:tt)+)?) => {
        $crate::console::print(format_args!($fmt $(, $($arg)+)?));
    }
}

#[macro_export]
macro_rules! println {
    ($fmt:literal $(, $($arg:tt)+)?) => {
        $crate::console::print(format_args!(concat!($fmt, "\n") $(, $($arg)+)?));
    }
}

pub fn getchar() -> u8 {
    let mut buf = [0];
    assert_eq!(crate::read(0, &mut buf), 1);
    buf[0]
}
