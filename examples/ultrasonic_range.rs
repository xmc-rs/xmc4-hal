//! HC-SR04 distance with the error cases from the better-echo sketch.
//!
//! Port of the PlatformIO `ultrasonic/betterecho` sketch. Echo times below
//! 10 µs are errors: 2 means the echo line was already high, 1 means the
//! echo never started, 0 means the pulse timed out. Valid distances are
//! 4 cm to 500 cm. `P1.6` is the "no reading" indicator and `P1.7` is the
//! "too close" indicator; both are driven low while the condition holds,
//! which is how that sketch marks an error.
//!
//! `P1.4` trigger, `P1.5` echo. `P1.0` / `P1.1` are USIC0 channel 0 TX / RX
//! at 115200 baud, alternate function 2.

#![no_std]
#![no_main]

extern crate panic_semihosting;
use core::ops::Deref;

use cortex_m::peripheral::DWT;
use cortex_m_rt::entry;
use hal::delay::Delay;
use hal::pac;
use hal::port::PortExt;
use hal::scu::ScuExt;
use hal::serial::Serial;
use hal::time::U32Ext;
use hal::usic::UsicExt;
use xmc4_hal as hal;
use xmc4_hal::hal::delay::DelayNs;
use xmc4_hal::hal::digital::{InputPin, OutputPin};

const INTERVAL_MS: u32 = 50;
const SCALE_CM: u32 = 58;
const MAX_ECHO_US: u32 = 30_000;
const MAX_START_US: u32 = 1_000;
const MIN_RANGE_CM: u32 = 4;
const MAX_RANGE_CM: u32 = 500;
const MAX_ERROR: u32 = 10;

#[entry]
fn main() -> ! {
    let mut cp = cortex_m::Peripherals::take().unwrap();
    let p = pac::Peripherals::take().unwrap();
    let mut scu = p.SCU_CLK.constrain();
    let clocks = scu.cfgr().freeze();
    let cycles_per_us = (clocks.cpu().0 / 1_000_000).max(1);
    cp.DCB.enable_trace();
    cp.DWT.enable_cycle_counter();
    let mut delay = Delay::new(cp.SYST, &clocks);

    let usic = p.USIC0.constrain(&mut scu);
    let port = p.PORT1.split();
    let mut trigger = port.p1_4.into_push_pull_output();
    trigger.set_low().ok();
    let mut echo = port.p1_5.into_floating_input();
    let mut no_reading = port.p1_6.into_push_pull_output();
    let mut too_close = port.p1_7.into_push_pull_output();
    no_reading.set_high().ok();
    too_close.set_high().ok();
    let mut serial = Serial::new(
        usic.channel(p.USIC0_CH0),
        port.p1_0.into_alternate_push_pull::<2>(),
        port.p1_1.into_alternate_push_pull::<2>(),
        &clocks,
        115_200.bps(),
    )
    .unwrap();
    write_str(&mut serial, "PC Services - Better Range test\r\n");

    let probe = echo_time_us(&mut trigger, &mut echo, &mut delay, cycles_per_us);
    if probe <= MAX_ERROR {
        write_str(&mut serial, "No unit found - Error = ");
        write_u32(&mut serial, probe);
        write_str(&mut serial, "\r\n");
    }

    loop {
        delay.delay_ms(INTERVAL_MS);
        no_reading.set_high().ok();
        too_close.set_high().ok();

        let echo_us = echo_time_us(&mut trigger, &mut echo, &mut delay, cycles_per_us);
        if echo_us > MAX_ERROR {
            let distance = echo_us / SCALE_CM;
            if (MIN_RANGE_CM..=MAX_RANGE_CM).contains(&distance) {
                write_u32(&mut serial, distance);
                write_str(&mut serial, "\r\n");
            }
            if distance > MAX_RANGE_CM {
                no_reading.set_low().ok();
            }
            if distance < MIN_RANGE_CM {
                too_close.set_low().ok();
            }
        } else {
            write_str(&mut serial, "Error\t");
            write_u32(&mut serial, echo_us);
            write_str(&mut serial, "\r\n");
            no_reading.set_low().ok();
            too_close.set_low().ok();
        }
    }
}

fn echo_time_us(
    trigger: &mut impl OutputPin,
    echo: &mut impl InputPin,
    delay: &mut Delay,
    cycles_per_us: u32,
) -> u32 {
    if echo.is_high().unwrap_or(false) {
        return 2;
    }
    trigger.set_high().ok();
    delay.delay_us(10);
    trigger.set_low().ok();

    let start = DWT::cycle_count();
    while echo.is_low().unwrap_or(true) {
        if elapsed_us(start, cycles_per_us) > MAX_START_US {
            return 1;
        }
    }
    let high = DWT::cycle_count();
    while echo.is_high().unwrap_or(false) {
        if elapsed_us(high, cycles_per_us) > MAX_ECHO_US {
            return 0;
        }
    }
    elapsed_us(high, cycles_per_us)
}

fn elapsed_us(start_cycles: u32, cycles_per_us: u32) -> u32 {
    DWT::cycle_count().wrapping_sub(start_cycles) / cycles_per_us
}

fn write_str<C, TX, RX>(serial: &mut Serial<C, TX, RX>, text: &str)
where
    C: Deref<Target = hal::pac::usic0_ch0::RegisterBlock>,
{
    for byte in text.bytes() {
        serial.write_blocking(byte);
    }
}

fn write_u32<C, TX, RX>(serial: &mut Serial<C, TX, RX>, mut value: u32)
where
    C: Deref<Target = hal::pac::usic0_ch0::RegisterBlock>,
{
    let mut buf = [0u8; 10];
    let mut index = buf.len();
    loop {
        index -= 1;
        buf[index] = b'0' + (value % 10) as u8;
        value /= 10;
        if value == 0 {
            break;
        }
    }
    for byte in &buf[index..] {
        serial.write_blocking(*byte);
    }
}
