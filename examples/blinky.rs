//! One-second LED blink.
//!
//! Port of the PlatformIO `arduino-blink` sketch: the LED is on for one
//! second, then off for one second. `P1.0` stands in for `LED_BUILTIN`.

#![no_std]
#![no_main]

extern crate panic_semihosting;
use cortex_m_rt::entry;
use hal::delay::Delay;
use hal::pac;
use hal::port::PortExt;
use hal::scu::ScuExt;
use xmc4_hal as hal;
use xmc4_hal::hal::digital::OutputPin;

#[entry]
fn main() -> ! {
    let cp = cortex_m::Peripherals::take().unwrap();
    let p = pac::Peripherals::take().unwrap();
    let mut scu = p.SCU_CLK.constrain();
    let clocks = scu.cfgr().freeze();
    let mut delay = Delay::new(cp.SYST, &clocks);
    let mut led = p.PORT1.split().p1_0.into_push_pull_output();

    loop {
        led.set_high().ok();
        delay.delay_ms(1_000_u32);
        led.set_low().ok();
        delay.delay_ms(1_000_u32);
    }
}
