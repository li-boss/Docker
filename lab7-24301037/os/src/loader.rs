use alloc::vec::Vec;
use lazy_static::lazy_static;

extern "C" {
    fn _num_app();
    fn _app_names();
}
fn count() -> usize {
    unsafe { (_num_app as *const () as *const usize).read() }
}
fn image(index: usize) -> &'static [u8] {
    assert!(index < count());
    let table = _num_app as *const () as *const usize;
    unsafe {
        let start = table.add(1 + 2 * index).read();
        let end = table.add(2 + 2 * index).read();
        core::slice::from_raw_parts(start as *const u8, end - start)
    }
}
lazy_static! {
    static ref APP_NAMES: Vec<&'static str> = {
        let mut names = Vec::new();
        let mut start = _app_names as *const () as *const u8;
        for _ in 0..count() {
            let mut len = 0;
            unsafe {
                while start.add(len).read() != 0 { len += 1; }
                names.push(core::str::from_utf8(core::slice::from_raw_parts(start, len)).unwrap());
                start = start.add(len + 1);
            }
        }
        names
    };
}
pub fn get_app_data_by_name(name: &str) -> Option<&'static [u8]> {
    APP_NAMES.iter().position(|&item| item == name).map(image)
}
pub fn list_apps() {
    println!("Apps:");
    for name in APP_NAMES.iter() {
        println!("  {}", name);
    }
}
