#![no_std]
#![no_main]

mod delay;
mod gpio;

use core::sync::atomic::{AtomicBool, Ordering};
use cortex_m_rt::entry;
use gpio::{Input, Level, Output, Peripherals};
use nxp_pac::interrupt;
use panic_halt as _;

static BUTTON_PRESSED: AtomicBool = AtomicBool::new(false);

use core::{arch::global_asm, mem::MaybeUninit};

#[unsafe(no_mangle)]
#[unsafe(link_section = ".uninit.PRIMASK_AT_BOOT")]
static mut PRIMASK_AT_BOOT: MaybeUninit<u32> = MaybeUninit::uninit();

global_asm!(
    ".section .text.__pre_init, \"ax\"",
    ".global __pre_init",
    ".thumb_func",
    "__pre_init:",
    "mrs r0, primask",
    "ldr r1, ={slot}",
    "str r0, [r1]",
    "bx lr",
    slot = sym PRIMASK_AT_BOOT,
);

#[interrupt]
fn GPIO3() {
    let gpio = nxp_pac::GPIO3;
    let flags = gpio.isfr(0).read().0;
    if flags & (1 << 8) != 0 {
        gpio.isfr(0).write_value(nxp_pac::gpio::Isfr(1 << 8));
        BUTTON_PRESSED.store(true, Ordering::Release);
    }
}

#[entry]
fn main() -> ! {
    let p = Peripherals::take().unwrap();

    let mut green = Output::new(p.p3_13, Level::High);
    let mut blue = Output::new(p.p3_0, Level::High);
    let mut red = Output::new(p.p3_12, Level::High);
    let mut led = Output::new(p.p3_14, Level::Low);
    let mut button = Input::new(p.p3_8, gpio::Pull::Up);

    button.enable_falling_edge_interrupt();

    loop {
        if BUTTON_PRESSED.swap(false, Ordering::AcqRel) {
            green.toggle();
            blue.toggle();
            red.toggle();
            led.toggle();
        }
        cortex_m::asm::wfi();
    }
}
