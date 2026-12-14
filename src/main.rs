#![no_std]
#![no_main]

use core::arch::asm;
use cortex_m_rt::entry;
use nxp_pac::gpio::Gpio;
use panic_halt as _;

pub struct Output {
    gpio: Gpio,
    pin: usize,
}

impl Output {
    pub fn new_port3(pin: usize, initial_high: bool) -> Self {
        enable_gpio3_clks();

        let gpio = nxp_pac::GPIO3;
        let gpio_mux = nxp_pac::port::Mux::Mux0;
        let port = nxp_pac::PORT3;
        match pin {
            12 => port.pcr12().modify(|w| w.set_mux(gpio_mux)),
            13 => port.pcr13().modify(|w| w.set_mux(gpio_mux)),
            _ => panic!("pin not supported on PORT3"),
        }
        // initial level before enabling the output
        if initial_high {
            gpio.psor().write(|w| w.set_ptso(pin, true));
        } else {
            gpio.pcor().write(|w| w.set_ptco(pin, true));
        }
        // set pin as output
        gpio.pddr().modify(|w| {
            w.set_pdd(pin, true);
        });

        Self { gpio, pin }
    }

    pub fn set_high(&mut self) {
        self.gpio.psor().write(|w| w.set_ptso(self.pin, true));
    }

    pub fn set_low(&mut self) {
        self.gpio.pcor().write(|w| w.set_ptco(self.pin, true));
    }

    pub fn toggle(&mut self) {
        self.gpio.ptor().write(|w| w.set_ptto(self.pin, true));
    }
}
fn enable_gpio3_clks() {
    let mrcc = nxp_pac::MRCC0;
    // setting the clock
    mrcc.mrcc_glb_cc1().modify(|w| {
        w.set_port3(true);
        w.set_gpio3(true);
    });

    // release resets
    mrcc.mrcc_glb_rst1().modify(|w| {
        w.set_port3(true);
        w.set_gpio3(true);
    });
}

fn delay() {
    for _ in 0..100000 {
        unsafe {
            asm!("nop");
        }
    }
}
#[entry]
fn main() -> ! {
    let mut green = Output::new_port3(13, true);
    let mut red = Output::new_port3(12, true);
    loop {
        green.toggle();
        delay();
        red.toggle();
        delay();
    }
}
