#![allow(dead_code)]

use cortex_m::peripheral::{SYST, syst::SystClkSource};
use embedded_hal::delay::DelayNs;

const MAX_TICKS: u64 = 1 << 24;

pub struct Delay {
    syst: SYST,
    ticks_per_us: u32,
}

impl Delay {
    pub fn new(mut syst: SYST, core_hz: u32) -> Self {
        syst.set_clock_source(SystClkSource::Core);

        Self {
            syst,
            ticks_per_us: core_hz / 1_000_000,
        }
    }

    pub fn delay_ticks(&mut self, mut ticks: u64) {
        while ticks > 0 {
            let chunk = ticks.min(MAX_TICKS);

            //period is RELOAD + 1; a period of 0 never sets COUNTFLAG
            self.syst.set_reload((chunk as u32 - 1).max(1));
            self.syst.clear_current();
            self.syst.enable_counter();
            while !self.syst.has_wrapped() {}
            self.syst.disable_counter();

            ticks -= chunk;
        }
    }
}

impl DelayNs for Delay {
    fn delay_ns(&mut self, ns: u32) {
        // round up , we need to wait at least the requested time
        let ticks = (ns as u64 * self.ticks_per_us as u64).div_ceil(1000);
        self.delay_ticks(ticks);
    }

    // override the defaults, which loop over delay_ns and add overhead
    fn delay_us(&mut self, us: u32) {
        self.delay_ticks(us as u64 * self.ticks_per_us as u64);
    }

    fn delay_ms(&mut self, ms: u32) {
        self.delay_ticks(ms as u64 * 1_000 * self.ticks_per_us as u64);
    }
}
