#![no_std]
#![no_main]

mod vga;

use core::panic::PanicInfo;

#[panic_handler]
fn panic(info: &PanicInfo) -> ! {
    vga::WRITER.lock().set_color(0x4f); // white on red
    println!("{}", info);
    loop {}
}

#[unsafe(no_mangle)]
pub extern "C" fn _start() -> ! {
    {
        let mut w = vga::WRITER.lock();
        w.set_color(0x17); // grey on blue, like your screenshot
        w.clear();
    }
    println!("hollowOS: no one has logged in for {} days.", 6767);
    println!("the door at the end of the hall is open.");

    loop {}
}
