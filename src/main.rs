#![feature(abi_x86_interrupt)]
#![no_std]
#![no_main]

use core::{arch::asm, panic::PanicInfo};

mod limine;
mod port;
mod serial;
mod console;
mod gdt;
mod idt;

#[unsafe(no_mangle)]
pub extern "C" fn _start() -> !{
    crate::serial::serial_init();
    crate::gdt::init();
    println!("GDT+TSS loaded");
    crate::idt::init();
    println!("IDT loaded");
    // === THROWAWAY: prove a real fault is caught, not silent-rebooted (delete after) ===
    unsafe { core::ptr::read_volatile(0xdead_beef as *const u8); }
    // === END DEMO ===
    loop { halt(); }
}

#[panic_handler]
fn panic(info: &PanicInfo) -> !{
    crate::console::_print(format_args!("PANIC: {}\n", info));
    loop { halt() }
}

fn halt() {
    unsafe { asm!("hlt") };
}
