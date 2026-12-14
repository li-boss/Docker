#![no_std]
#![no_main]
#[macro_use] extern crate user_lib;
#[repr(C, align(4096))]
struct Pages([u8;8192]);
static mut DATA: Pages = Pages([0;8192]);
#[no_mangle]
fn main()->i32 {
    let tag = 65u8;
    let p = unsafe { core::ptr::addr_of_mut!(DATA.0).cast::<u8>() };
    unsafe {
        for i in 0..8192 {
            assert_eq!(p.add(i).read_volatile(),0);
            p.add(i).write_volatile(tag);
        }
        println!("mem {} va={:#x} ready",tag as char,p as usize);
        user_lib::yield_();
        for i in 0..8192 { assert_eq!(p.add(i).read_volatile(),tag); }
        assert_eq!(user_lib::write(1,core::slice::from_raw_parts(p.add(4092),8)),8);
    }
    println!(" mem {} PASS",tag as char);
    0
}
