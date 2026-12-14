#![no_std]
#![no_main]

use core::arch::asm;
use core::sync::atomic::{AtomicBool, Ordering};
use cortex_m_rt::entry;
use nxp_pac::gpio::Gpio;
use nxp_pac::port::{Mux, Mux3};
use panic_halt as _;

pub enum Level {
    Low,
    High,
}

pub trait GpioPin {
    const PIN: usize;
    fn gpio() -> Gpio;
    fn init();
}

macro_rules! impl_pin {
    ($name:ident , $n:literal , $pcr:ident, $mux:expr ) => {
        pub struct $name(());
        impl GpioPin for $name {
            const PIN: usize = $n;
            fn gpio() -> Gpio {
                nxp_pac::GPIO3
            }
            fn init() {
                enable_gpio3_clks();
                nxp_pac::PORT3.$pcr().modify(|w| w.set_mux($mux));
            }
        }
    };
}

impl_pin!(P3_0, 0, pcr0, Mux::Mux0);
impl_pin!(P3_1, 0, pcr1, Mux::Mux0);
impl_pin!(P3_2, 0, pcr2, Mux3::Mux0);
impl_pin!(P3_6, 0, pcr6, Mux::Mux0);
impl_pin!(P3_7, 0, pcr7, Mux::Mux0);
impl_pin!(P3_8, 0, pcr8, Mux::Mux0);
impl_pin!(P3_9, 0, pcr9, Mux::Mux0);
impl_pin!(P3_10, 0, pcr10, Mux::Mux0);
impl_pin!(P3_11, 0, pcr11, Mux::Mux0);
impl_pin!(P3_12, 12, pcr12, Mux::Mux0);
impl_pin!(P3_13, 13, pcr13, Mux::Mux0);
impl_pin!(P3_14, 14, pcr14, Mux::Mux0);
impl_pin!(P3_15, 15, pcr15, Mux::Mux0);
impl_pin!(P3_16, 16, pcr16, Mux3::Mux0);
impl_pin!(P3_17, 17, pcr17, Mux3::Mux0);
impl_pin!(P3_18, 18, pcr18, Mux3::Mux0);
impl_pin!(P3_19, 19, pcr19, Mux3::Mux0);
impl_pin!(P3_20, 20, pcr20, Mux3::Mux0);
impl_pin!(P3_21, 21, pcr21, Mux3::Mux0);
impl_pin!(P3_22, 22, pcr22, Mux3::Mux0);
impl_pin!(P3_27, 27, pcr27, Mux3::Mux0);
impl_pin!(P3_28, 28, pcr28, Mux3::Mux0);
impl_pin!(P3_29, 29, pcr29, Mux::Mux0);
impl_pin!(P3_30, 30, pcr30, Mux::Mux0);
impl_pin!(P3_31, 31, pcr31, Mux::Mux0);
pub struct Peripherals {
    pub p3_0: P3_0,
    pub p3_1: P3_1,
    pub p3_2: P3_2,
    pub p3_6: P3_6,
    pub p3_7: P3_7,
    pub p3_8: P3_8,
    pub p3_9: P3_9,
    pub p3_10: P3_10,
    pub p3_11: P3_11,
    pub p3_12: P3_12,
    pub p3_13: P3_13,
    pub p3_14: P3_14,
    pub p3_15: P3_15,
    pub p3_16: P3_16,
    pub p3_17: P3_17,
    pub p3_18: P3_18,
    pub p3_19: P3_19,
    pub p3_20: P3_20,
    pub p3_21: P3_21,
    pub p3_22: P3_22,
    pub p3_27: P3_27,
    pub p3_28: P3_28,
    pub p3_29: P3_29,
    pub p3_30: P3_30,
    pub p3_31: P3_31,
}

static TAKEN: AtomicBool = AtomicBool::new(false);

impl Peripherals {
    pub fn take() -> Option<Self> {
        if TAKEN.swap(true, Ordering::AcqRel) {
            None
        } else {
            Some(Self {
                p3_0: P3_0(()),
                p3_1: P3_1(()),
                p3_2: P3_2(()),
                p3_6: P3_6(()),
                p3_7: P3_7(()),
                p3_8: P3_8(()),
                p3_9: P3_9(()),
                p3_10: P3_10(()),
                p3_11: P3_11(()),
                p3_12: P3_12(()),
                p3_13: P3_13(()),
                p3_14: P3_14(()),
                p3_15: P3_15(()),
                p3_16: P3_16(()),
                p3_17: P3_17(()),
                p3_18: P3_18(()),
                p3_19: P3_19(()),
                p3_20: P3_20(()),
                p3_21: P3_21(()),
                p3_22: P3_22(()),
                p3_27: P3_27(()),
                p3_28: P3_28(()),
                p3_29: P3_29(()),
                p3_30: P3_30(()),
                p3_31: P3_31(()),
            })
        }
    }
}

pub struct Output {
    gpio: Gpio,
    pin: usize,
}

impl Output {
    pub fn new<P: GpioPin>(_pin: P, level: Level) -> Self {
        P::init();

        // initial level before enabling the output
        match level {
            Level::Low => P::gpio().pcor().write(|w| w.set_ptco(P::PIN, true)),
            Level::High => P::gpio().psor().write(|w| w.set_ptso(P::PIN, true)),
        }

        // set pin as output
        P::gpio().pddr().modify(|w| {
            w.set_pdd(P::PIN, true);
        });

        Self {
            gpio: P::gpio(),
            pin: P::PIN,
        }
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
    for _ in 0..50000 {
        unsafe {
            asm!("nop");
        }
    }
}
#[entry]
fn main() -> ! {
    let p = Peripherals::take().unwrap();
    let mut green = Output::new(p.p3_13, Level::High);
    let mut red = Output::new(p.p3_12, Level::High);
    let mut led = Output::new(p.p3_14, Level::Low);
    loop {
        green.toggle();
        delay();
        red.toggle();
        delay();
        led.toggle();
        delay();
    }
}
