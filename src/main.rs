#![no_std]
#![no_main]

use core::panic::PanicInfo;

/// called on panic
#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    loop {}
}

/// message
static MSG: &[u8]= b"hollowOS: no one has logged in for 6767 days.";

/// entry point (replaces main)
#[unsafe(no_mangle)]
pub extern "C" fn _start() -> ! {
    let vga = 0xb8000 as *mut u8;
    for (i, &byte) in MSG.iter().enumerate() {
        unsafe {
            vga.add(i * 2).write_volatile(byte);
            vga.add(i * 2 + 1).write_volatile(0x17); // light grey on blue
        }
    }
    loop {}
}
