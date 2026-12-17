#![allow(dead_code)]

use core::convert::Infallible;
use core::sync::atomic::{AtomicBool, Ordering};
use embedded_hal::digital::{ErrorType, InputPin, OutputPin, StatefulOutputPin};
use nxp_pac::gpio::Gpio;
use nxp_pac::port::{Mux, Mux3};

impl ErrorType for Output {
    type Error = Infallible;
}

impl ErrorType for Input {
    type Error = Infallible;
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Level {
    Low,
    High,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pull {
    None,
    Up,
    Down,
}

mod sealed {
    use super::{Gpio, Pull};

    pub trait Sealed {
        const PIN: usize;
        fn gpio() -> Gpio;
        fn init(&mut self);
        fn configure_pull(&mut self, pull: Pull);
        fn irq() -> nxp_pac::Interrupt;
    }
}

pub trait GpioPin: sealed::Sealed {}

macro_rules! pins {
    ($(
        $gpio:ident, $port:ident, $enable:ident {
            $($field:ident: $name:ident = ($n:literal, $pcr:ident, $mux:expr),)*
        }
    )*) => {
        $($(
            pub struct $name(());

            impl GpioPin for $name {}

            impl sealed::Sealed for $name {
                const PIN: usize = $n;

                fn gpio() -> Gpio {
                    nxp_pac::$gpio
                }

                fn init(&mut self) {
                    $enable();
                    nxp_pac::$port.$pcr().modify(|w| w.set_mux($mux));
                }

                fn configure_pull(&mut self, pull: Pull) {
                    nxp_pac::$port.$pcr().modify(|w| {
                        w.set_ibe(true);
                        match pull {
                            Pull::None => w.set_pe(false),
                            Pull::Up => {
                                w.set_ps(true);
                                w.set_pe(true);
                            }
                            Pull::Down => {
                                w.set_ps(false);
                                w.set_pe(true);
                            }
                        }
                    });
                }

                fn irq() -> nxp_pac::Interrupt {
                    nxp_pac::Interrupt::$gpio
                }
            }
        )*)*

        pub struct Peripherals {
            $($(pub $field: $name,)*)*
        }

        static TAKEN: AtomicBool = AtomicBool::new(false);

        impl Peripherals {
            pub fn take() -> Option<Self> {
                if TAKEN.swap(true, Ordering::AcqRel) {
                    None
                } else {
                    Some(Self {
                        $($($field: $name(()),)*)*
                    })
                }
            }
        }
    };
}

pins! {
    GPIO1, PORT1, enable_gpio1_clks {
        p1_7: P1_7 = (7, pcr7, Mux::Mux0),
    }
    GPIO3, PORT3, enable_gpio3_clks {
        p3_0: P3_0 = (0, pcr0, Mux::Mux0),
        p3_1: P3_1 = (1, pcr1, Mux::Mux0),
        p3_2: P3_2 = (2, pcr2, Mux3::Mux0),
        p3_6: P3_6 = (6, pcr6, Mux::Mux0),
        p3_7: P3_7 = (7, pcr7, Mux::Mux0),
        p3_8: P3_8 = (8, pcr8, Mux::Mux0),
        p3_9: P3_9 = (9, pcr9, Mux::Mux0),
        p3_10: P3_10 = (10, pcr10, Mux::Mux0),
        p3_11: P3_11 = (11, pcr11, Mux::Mux0),
        p3_12: P3_12 = (12, pcr12, Mux::Mux0),
        p3_13: P3_13 = (13, pcr13, Mux::Mux0),
        p3_14: P3_14 = (14, pcr14, Mux::Mux0),
        p3_15: P3_15 = (15, pcr15, Mux::Mux0),
        p3_16: P3_16 = (16, pcr16, Mux3::Mux0),
        p3_17: P3_17 = (17, pcr17, Mux3::Mux0),
        p3_18: P3_18 = (18, pcr18, Mux3::Mux0),
        p3_19: P3_19 = (19, pcr19, Mux3::Mux0),
        p3_20: P3_20 = (20, pcr20, Mux3::Mux0),
        p3_21: P3_21 = (21, pcr21, Mux3::Mux0),
        p3_22: P3_22 = (22, pcr22, Mux3::Mux0),
        p3_27: P3_27 = (27, pcr27, Mux3::Mux0),
        p3_28: P3_28 = (28, pcr28, Mux3::Mux0),
        p3_29: P3_29 = (29, pcr29, Mux::Mux0),
        p3_30: P3_30 = (30, pcr30, Mux::Mux0),
        p3_31: P3_31 = (31, pcr31, Mux::Mux0),
    }
}
pub struct Output {
    gpio: Gpio,
    pin: usize,
}

pub struct Input {
    gpio: Gpio,
    pin: usize,
    irq: nxp_pac::Interrupt,
}

impl Output {
    pub fn new<P: GpioPin>(mut pin: P, level: Level) -> Self {
        pin.init();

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

impl Input {
    pub fn new<P: GpioPin>(mut pin: P, pull: Pull) -> Self {
        pin.init();

        pin.configure_pull(pull);

        let gpio = P::gpio();
        gpio.pddr().modify(|w| w.set_pdd(P::PIN, false));

        Self {
            gpio,
            pin: P::PIN,
            irq: P::irq(),
        }
    }

    pub fn is_high(&mut self) -> bool {
        self.gpio.pdir().read().pdi(self.pin)
    }

    pub fn is_low(&mut self) -> bool {
        !self.is_high()
    }

    pub fn level(&mut self) -> Level {
        if self.is_high() {
            Level::High
        } else {
            Level::Low
        }
    }

    pub fn enable_falling_edge_interrupt(&mut self) {
        // clear any stale flag
        self.gpio
            .isfr(0)
            .write_value(nxp_pac::gpio::Isfr(1 << self.pin));

        // channel 0 and falling edge (0xA)
        self.gpio.icr(self.pin).modify(|w| {
            w.set_irqc(nxp_pac::gpio::Irqc::Irqc10);
            w.set_isf(false);
        });

        unsafe {
            cortex_m::peripheral::NVIC::unmask(self.irq);
        }
    }
}

impl OutputPin for Output {
    fn set_low(&mut self) -> Result<(), Self::Error> {
        Output::set_low(self);
        Ok(())
    }

    fn set_high(&mut self) -> Result<(), Self::Error> {
        Output::set_high(self);
        Ok(())
    }
}

impl StatefulOutputPin for Output {
    fn is_set_high(&mut self) -> Result<bool, Self::Error> {
        Ok(self.gpio.pdor().read().pdo(self.pin))
    }

    fn is_set_low(&mut self) -> Result<bool, Self::Error> {
        Ok(!self.gpio.pdor().read().pdo(self.pin))
    }

    fn toggle(&mut self) -> Result<(), Self::Error> {
        Output::toggle(self);
        Ok(())
    }
}

impl InputPin for Input {
    fn is_high(&mut self) -> Result<bool, Self::Error> {
        Ok(self.is_high())
    }

    fn is_low(&mut self) -> Result<bool, Self::Error> {
        Ok(self.is_low())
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
fn enable_gpio1_clks() {
    let mrcc = nxp_pac::MRCC0;
    // setting the clock
    mrcc.mrcc_glb_cc1().modify(|w| {
        w.set_port1(true);
        w.set_gpio1(true);
    });

    // release resets
    mrcc.mrcc_glb_rst1().modify(|w| {
        w.set_port1(true);
        w.set_gpio1(true);
    });
}
