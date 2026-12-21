mod context;

pub use context::TrapContext;

use core::arch::global_asm;
use riscv::register::scause::Trap;
use riscv::register::stvec::TrapMode;
use riscv::register::{scause, sie, stval, stvec};

use crate::syscall::syscall;
use crate::task::{exit_current_and_run_next, suspend_current_and_run_next};
use crate::timer::set_next_trigger;

global_asm!(include_str!("trap.S"));

pub fn init() {
    unsafe extern "C" {
        fn __alltraps();
    }
    unsafe {
        stvec::write(__alltraps as *const () as usize, TrapMode::Direct);
    }
}

pub fn enable_timer_interrupt() {
    unsafe {
        sie::set_stimer();
    }
}

#[unsafe(no_mangle)]
pub fn trap_handler(cx: &mut TrapContext) -> &mut TrapContext {
    let scause = scause::read();
    let stval = stval::read();
    match scause.cause() {
        Trap::Exception(code) => match code {
            // Environment call from U-mode（系统调用）
            8 => {
                cx.sepc += 4;
                cx.x[10] = syscall(cx.x[17], [cx.x[10], cx.x[11], cx.x[12]]) as usize;
            }
            // Store/AMO access fault / page fault（非法写内存）
            7 | 15 => {
                println!("[kernel] PageFault in application, core dumped.");
                exit_current_and_run_next();
            }
            // Illegal instruction（如用户态执行 sret）
            2 => {
                println!("[kernel] IllegalInstruction in application, core dumped.");
                exit_current_and_run_next();
            }
            _ => {
                panic!("Unsupported trap exception code {}, stval = {:#x}!", code, stval);
            }
        },
        Trap::Interrupt(code) => match code {
            // Supervisor timer interrupt
            5 => {
                set_next_trigger();
                suspend_current_and_run_next();
            }
            _ => {
                panic!("Unsupported trap interrupt code {}, stval = {:#x}!", code, stval);
            }
        },
    }
    cx
}
