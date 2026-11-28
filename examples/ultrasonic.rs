//! HC-SR04 distance, printed in centimetres.
//!
//! Port of the PlatformIO `ultrasonic/simple-echo` sketch. A 10 µs trigger
//! starts the burst. Distance is the echo width divided by 58. A timeout of
//! 30 ms (about 5 m) is reported as `Error`.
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
const MAX_ECHO_US: u32 = 30_000;
const SCALE_CM: u32 = 58;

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
    let mut serial = Serial::new(
        usic.channel(p.USIC0_CH0),
        port.p1_0.into_alternate_push_pull::<2>(),
        port.p1_1.into_alternate_push_pull::<2>(),
        &clocks,
        115_200.bps(),
    )
    .unwrap();
    write_str(&mut serial, "PC Services - Simple Range test\r\n");
    delay.delay_ms(50_u32);

    loop {
        delay.delay_ms(INTERVAL_MS);
        trigger.set_high().ok();
        delay.delay_us(10);
        trigger.set_low().ok();

        let width = pulse_high_us(&mut echo, cycles_per_us, MAX_ECHO_US);
        if let Some(width) = width {
            write_u32(&mut serial, width / SCALE_CM);
        } else {
            write_str(&mut serial, "Error\t0");
        }
        write_str(&mut serial, "\r\n");
    }
}

fn pulse_high_us(echo: &mut impl InputPin, cycles_per_us: u32, timeout_us: u32) -> Option<u32> {
    let wait_start = DWT::cycle_count();
    while echo.is_low().unwrap_or(true) {
        if elapsed_us(wait_start, cycles_per_us) > timeout_us {
            return None;
        }
    }
    let high_start = DWT::cycle_count();
    while echo.is_high().unwrap_or(false) {
        if elapsed_us(high_start, cycles_per_us) > timeout_us {
            return None;
        }
    }
    Some(elapsed_us(high_start, cycles_per_us))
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
