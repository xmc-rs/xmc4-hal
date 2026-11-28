//! shameless reuse from <https://github.com/stm32-rs/>
//! API for delays with the systick timer
//!
//! Please be aware of potential overflows when using `delay_us`.
//! E.g. at 48MHz the maximum delay is 89 seconds.
//!
//! Consider using the timers api as a more flexible interface
//!
//! # Example
//!
//! ``` no_run
//! use xmc4_hal::delay::Delay;
//! use xmc4_hal::time::Hertz;
//! use cortex_m::peripheral::Peripherals;
//!
//! let mut cp = cortex_m::Peripherals::take().unwrap();
//! let mut delay = Delay::from_hz(cp.SYST, Hertz(120_000_000));
//! loop {
//!     delay.delay_ms(1_000_u16);
//! }
//! ```

use cortex_m::peripheral::syst::SystClkSource;
use cortex_m::peripheral::SYST;
use embedded_hal_02::delay::DelayNs;

use crate::scu::Clocks;
use crate::time::Hertz;

/// System timer (SysTick) as a delay provider
#[derive(Clone, Debug)]
pub struct Delay {
    scale: u32,
}

const SYSTICK_RANGE: u32 = 0x0100_0000;

impl Delay {
    /// Configures SysTick as a delay provider using the frozen CPU clock.
    pub fn new(syst: SYST, clocks: &Clocks) -> Delay {
        Self::from_hz(syst, clocks.cpu())
    }

    /// Configures SysTick from an explicit core frequency.
    pub fn from_hz(mut syst: SYST, hz: Hertz) -> Delay {
        syst.set_clock_source(SystClkSource::Core);
        syst.set_reload(SYSTICK_RANGE - 1);
        syst.clear_current();
        syst.enable_counter();

        Delay {
            scale: (hz.0 / 1_000_000).max(1),
        }
    }

    fn delay_us_inner(&mut self, us: u32) {
        const MAX_TICKS: u32 = 0x007F_FFFF;
        let mut total_ticks = us.saturating_mul(self.scale);

        while total_ticks != 0 {
            let current_ticks = if total_ticks <= MAX_TICKS {
                total_ticks
            } else {
                MAX_TICKS
            };

            let start_count = SYST::get_current();
            total_ticks -= current_ticks;

            while (start_count.wrapping_sub(SYST::get_current()) % SYSTICK_RANGE) < current_ticks {}
        }
    }

    /// Delay for `ms` milliseconds.
    pub fn delay_ms(&mut self, ms: impl Into<u32>) {
        let mut ms = ms.into();
        const MAX_MS: u32 = 0x0000_FFFF;
        while ms != 0 {
            let current_ms = if ms <= MAX_MS { ms } else { MAX_MS };
            self.delay_us_inner(current_ms.saturating_mul(1_000));
            ms -= current_ms;
        }
    }
}

impl DelayNs for Delay {
    fn delay_ns(&mut self, ns: u32) {
        // `scale` is ticks per microsecond. Round sub-microsecond delays up to 1 µs.
        let us = if ns == 0 { 0 } else { (ns / 1_000).max(1) };
        self.delay_us_inner(us);
    }

    fn delay_us(&mut self, us: u32) {
        self.delay_us_inner(us);
    }
}
