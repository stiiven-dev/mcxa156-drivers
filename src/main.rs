#![no_std]
#![no_main]

mod gpio;

/* use core::arch::asm; */
use cortex_m_rt::entry;
use gpio::{Input, Level, Output, Peripherals, Pull};
use panic_halt as _;

/* fn delay() {
    for _ in 0..50000 {
        unsafe {
            asm!("nop");
        }
    }
} */
#[entry]
fn main() -> ! {
    let p = Peripherals::take().unwrap();
    let mut green = Output::new(p.p3_13, Level::High);
    let mut red = Output::new(p.p3_12, Level::High);
    let mut led = Output::new(p.p3_14, Level::Low);
    let button = Input::new(p.p1_7, Pull::None);

    // Initial state
    let mut was_pressed = button.is_low();
    loop {
        let is_pressed = button.is_low();

        // Detect transition: released -> pressed
        if is_pressed && !was_pressed {
            green.toggle();
            red.toggle();
            led.toggle();
        }

        was_pressed = is_pressed;
    }
}
