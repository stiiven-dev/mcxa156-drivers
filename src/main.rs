#![no_std]
#![no_main]

use core::arch::asm;
use cortex_m_rt::entry;
use nxp_pac::gpio::Gpio;
use nxp_pac::port::{Mux, Mux3};
use panic_halt as _;

macro_rules! mux {
    ($port:expr, $pcr:ident, $m:expr) => {
        $port.$pcr().modify(|w| w.set_mux($m))
    };
}

fn mux_gpio_port3(pin: usize) {
    let port = nxp_pac::PORT3;

    match pin {
        0 => mux!(port, pcr0, Mux::Mux0),
        1 => mux!(port, pcr1, Mux::Mux0),
        2 => mux!(port, pcr2, Mux3::Mux0),
        6 => mux!(port, pcr6, Mux::Mux0),
        7 => mux!(port, pcr7, Mux::Mux0),
        8 => mux!(port, pcr8, Mux::Mux0),
        9 => mux!(port, pcr9, Mux::Mux0),
        10 => mux!(port, pcr10, Mux::Mux0),
        11 => mux!(port, pcr11, Mux::Mux0),
        12 => mux!(port, pcr12, Mux::Mux0),
        13 => mux!(port, pcr13, Mux::Mux0),
        14 => mux!(port, pcr14, Mux::Mux0),
        15 => mux!(port, pcr15, Mux::Mux0),
        16 => mux!(port, pcr16, Mux3::Mux0),
        17 => mux!(port, pcr17, Mux3::Mux0),
        18 => mux!(port, pcr18, Mux3::Mux0),
        19 => mux!(port, pcr19, Mux3::Mux0),
        20 => mux!(port, pcr20, Mux3::Mux0),
        21 => mux!(port, pcr21, Mux3::Mux0),
        22 => mux!(port, pcr22, Mux3::Mux0),
        27 => mux!(port, pcr27, Mux3::Mux0),
        28 => mux!(port, pcr28, Mux3::Mux0),
        29 => mux!(port, pcr29, Mux::Mux0),
        30 => mux!(port, pcr30, Mux::Mux0),
        31 => mux!(port, pcr31, Mux::Mux0),
        _ => panic!("pin not supported on PORT3"),
    }
}

pub struct Output {
    gpio: Gpio,
    pin: usize,
}

impl Output {
    pub fn new_port3(pin: usize, initial_high: bool) -> Self {
        enable_gpio3_clks();

        let gpio = nxp_pac::GPIO3;
        mux_gpio_port3(pin);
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
    let mut led = Output::new_port3(14, false);
    loop {
        green.toggle();
        delay();
        red.toggle();
        delay();
        led.toggle();
        delay();
    }
}
