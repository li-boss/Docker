use core::arch::asm;
use core::cell::UnsafeCell;
use crate::{config::*, task::TaskContext, trap::TrapContext};

#[repr(align(4096))]
struct KernelStack { data: UnsafeCell<[u8; KERNEL_STACK_SIZE]> }
#[repr(align(4096))]
struct UserStack { data: UnsafeCell<[u8; USER_STACK_SIZE]> }
// Valid only for this single-hart kernel without nested interrupts.
unsafe impl Sync for KernelStack {}
unsafe impl Sync for UserStack {}
const KSTACK: KernelStack = KernelStack { data: UnsafeCell::new([0; KERNEL_STACK_SIZE]) };
const USTACK: UserStack = UserStack { data: UnsafeCell::new([0; USER_STACK_SIZE]) };
static KERNEL_STACK: [KernelStack; MAX_APP_NUM] = [KSTACK; MAX_APP_NUM];
static USER_STACK: [UserStack; MAX_APP_NUM] = [USTACK; MAX_APP_NUM];

impl KernelStack {
    fn get_sp(&self) -> usize { self.data.get() as usize + KERNEL_STACK_SIZE }
    fn push_context(&self, trap_cx: TrapContext, task_cx: TaskContext) -> *mut TaskContext {
        let trap = (self.get_sp() - core::mem::size_of::<TrapContext>()) as *mut TrapContext;
        let task = (trap as usize - core::mem::size_of::<TaskContext>()) as *mut TaskContext;
        unsafe { trap.write(trap_cx); task.write(task_cx); }
        task
    }
}
impl UserStack {
    fn get_sp(&self) -> usize { self.data.get() as usize + USER_STACK_SIZE }
}

pub fn get_base_i(app_id: usize) -> usize {
    APP_BASE_ADDRESS + app_id * APP_SIZE_LIMIT
}
pub fn get_num_app() -> usize {
    extern "C" { fn _num_app(); }
    unsafe { (_num_app as *const () as *const usize).read_volatile() }
}

pub fn load_apps() {
    extern "C" { fn _num_app(); fn ekernel(); }
    let num_app = get_num_app();
    assert!(num_app > 0 && num_app <= MAX_APP_NUM, "Invalid application count");
    assert!((ekernel as *const () as usize) <= APP_BASE_ADDRESS, "Kernel overlaps apps");
    assert_eq!(core::mem::size_of::<TrapContext>(), 34 * 8);
    assert_eq!(core::mem::size_of::<TaskContext>(), 13 * 8);
    let ptr = _num_app as *const () as *const usize;
    let starts = unsafe { core::slice::from_raw_parts(ptr.add(1), num_app + 1) };
    println!("[kernel] num_app = {}", num_app);
    println!("[kernel] TrapContext = {} bytes, TaskContext = {} bytes",
        core::mem::size_of::<TrapContext>(), core::mem::size_of::<TaskContext>());
    for i in 0..num_app {
        assert!(starts[i + 1] > starts[i], "Empty or reversed app image");
        let len = starts[i + 1] - starts[i];
        assert!(len <= APP_SIZE_LIMIT, "Application exceeds load area");
        let base = get_base_i(i);
        for addr in base..base + APP_SIZE_LIMIT {
            unsafe { (addr as *mut u8).write_volatile(0); }
        }
        unsafe {
            let src = core::slice::from_raw_parts(starts[i] as *const u8, len);
            let dst = core::slice::from_raw_parts_mut(base as *mut u8, len);
            dst.copy_from_slice(src);
        }
        println!("[kernel] app_{} -> {:#x}, size={}", i, base, len);
    }
    // Synchronize instruction fetch AFTER writing all executable images.
    unsafe { asm!("fence.i"); }
}

pub fn init_app_cx(app_id: usize) -> *mut TaskContext {
    assert!(app_id < get_num_app());
    let task_cx = KERNEL_STACK[app_id].push_context(
        TrapContext::app_init_context(get_base_i(app_id), USER_STACK[app_id].get_sp()),
        TaskContext::goto_restore(),
    );
    println!("[kernel] app_{} user_sp={:#x}, kernel_sp={:#x}, task_cx={:#x}",
        app_id, USER_STACK[app_id].get_sp(), KERNEL_STACK[app_id].get_sp(), task_cx as usize);
    task_cx
}
