#![no_std]
#![no_main]

use core::arch::asm;
use cortex_m_rt::entry;
use panic_halt as _;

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

fn enable_pin13() {
    let port3 = nxp_pac::PORT3;
    port3.pcr13().modify(|w| {
        w.set_mux(nxp_pac::port::Mux::Mux0);
    });
    let gpio3 = nxp_pac::GPIO3;
    gpio3.pddr().modify(|w| {
        w.set_pdd(13, true);
    });
}

fn toggle_pin13() {
    let gpio3 = nxp_pac::GPIO3;
    gpio3.ptor().write(|w| {
        w.set_ptto(13, true);
    });
}

fn delay() {
    for _ in 0..1000000 {
        unsafe {
            asm!("nop");
        }
    }
}
#[entry]
fn main() -> ! {
    enable_gpio3_clks();
    enable_pin13();
    loop {
        toggle_pin13();
        delay();
    }
}
