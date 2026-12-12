use core::fmt;
use spin::Mutex;

const WIDTH: usize = 80;
const HEIGHT: usize = 25;
const BUFFER: *mut u16 = 0xb8000 as *mut u16;

pub struct Writer {
    col: usize,
    color: u8,
}

impl Writer {
    fn read(&self, row: usize, col: usize) -> u16 {
        unsafe { BUFFER.add(row * WIDTH + col).read_volatile() }
    }

    fn write(&self, row: usize, col: usize, value: u16) {
        unsafe { BUFFER.add(row * WIDTH + col).write_volatile(value) }
    }

    pub fn set_color(&mut self, color: u8) {
        self.color = color;
    }

    pub fn clear(&mut self) {
        for row in 0..HEIGHT {
            self.clear_row(row);
        }
        self.col = 0;
    }

    fn clear_row(&self, row: usize) {
        let blank = ((self.color as u16) << 8) | b' ' as u16;
        for col in 0..WIDTH {
            self.write(row, col, blank);
        }
    }

    fn new_line(&mut self) {
        for row in 1..HEIGHT {
            for col in 0..WIDTH {
                let value = self.read(row, col);
                self.write(row - 1, col, value);
            }
        }
        self.clear_row(HEIGHT - 1);
        self.col = 0;
    }

    pub fn write_byte(&mut self, byte: u8) {
        match byte {
            b'\n' => self.new_line(),
            byte => {
                if self.col >= WIDTH {
                    self.new_line();
                }
                let value = ((self.color as u16) << 8) | byte as u16;
                self.write(HEIGHT - 1, self.col, value);
                self.col += 1;
            }
        }
    }
}

impl fmt::Write for Writer {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        for byte in s.bytes() {
            match byte {
                0x20..=0x7e | b'\n' => self.write_byte(byte),
                _ => self.write_byte(0xfe), // unprintable -> ■
            }
        }
        Ok(())
    }
}

pub static WRITER: Mutex<Writer> = Mutex::new(Writer { col: 0, color: 0x07 });

#[macro_export]
macro_rules! print {
    ($($arg:tt)*) => ($crate::vga::_print(format_args!($($arg)*)));
}

#[macro_export]
macro_rules! println {
    () => ($crate::print!("\n"));
    ($($arg:tt)*) => ($crate::print!("{}\n", format_args!($($arg)*)));
}

pub fn _print(args: fmt::Arguments) {
    use core::fmt::Write;
    WRITER.lock().write_fmt(args).unwrap();
}
