#![no_std]
#![no_main]

mod delay;
mod gpio;

const DEFAULT_SYSTEM_CLOCK: u32 = 48_000_000;

use cortex_m_rt::entry;
use delay::Delay;
use embedded_hal::delay::DelayNs;
use gpio::{Level, Output, Peripherals};
use panic_halt as _;

#[entry]
fn main() -> ! {
    let p = Peripherals::take().unwrap();
    let cp = cortex_m::Peripherals::take().unwrap();
    let mut delay = Delay::new(cp.SYST, DEFAULT_SYSTEM_CLOCK);

    let mut green = Output::new(p.p3_13, Level::High);
    let mut blue = Output::new(p.p3_0, Level::High);
    let mut red = Output::new(p.p3_12, Level::High);
    let mut led = Output::new(p.p3_14, Level::Low);

    loop {
        green.toggle();
        delay.delay_ms(250);
        blue.toggle();
        delay.delay_ms(250);
        red.toggle();
        delay.delay_ms(250);
        led.toggle();
        delay.delay_ms(250);
    }
}
