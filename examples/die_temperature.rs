//! Print the die temperature once per second.
//!
//! Port of the PlatformIO `device-control/DieTemperatureMeasurement` sketch.
//! The first conversion is discarded. Degrees Celsius follow the XMC4000
//! formula `(RESULT - 605) / 2.05`.
//!
//! `P1.0` is USIC0 channel 0 TX and `P1.1` is RX, alternate function 2,
//! 115200 baud.

#![no_std]
#![no_main]

extern crate panic_semihosting;
use core::ops::Deref;

use cortex_m_rt::entry;
use hal::delay::Delay;
use hal::pac;
use hal::port::PortExt;
use hal::scu::ScuExt;
use hal::serial::Serial;
use hal::time::U32Ext;
use hal::usic::UsicExt;
use xmc4_hal as hal;

#[entry]
fn main() -> ! {
    let cp = cortex_m::Peripherals::take().unwrap();
    let p = pac::Peripherals::take().unwrap();
    let mut scu = p.SCU_CLK.constrain();
    let clocks = scu.cfgr().freeze();
    let mut delay = Delay::new(cp.SYST, &clocks);

    let usic = p.USIC0.constrain(&mut scu);
    let port = p.PORT1.split();
    let mut serial = Serial::new(
        usic.channel(p.USIC0_CH0),
        port.p1_0.into_alternate_push_pull::<2>(),
        port.p1_1.into_alternate_push_pull::<2>(),
        &clocks,
        115_200.bps(),
    )
    .unwrap();

    scu.enable_temperature_sensor();
    let _ = measure_celsius(&scu);
    write_str(&mut serial, "XMC Die Temperature in Degree C\r\n");

    loop {
        delay.delay_ms(1_000_u32);
        match measure_celsius(&scu) {
            Some(celsius) => {
                write_str(&mut serial, "Die Temperature\t");
                write_i32(&mut serial, celsius);
                write_str(&mut serial, "\r\n");
            }
            None => write_str(&mut serial, "Die Temperature\tbusy\r\n"),
        }
    }
}

fn measure_celsius(scu: &hal::scu::Scu) -> Option<i32> {
    let _ = scu.start_temperature_measurement();
    let mut spins = 0u32;
    while scu.is_temperature_sensor_busy() {
        spins = spins.saturating_add(1);
        if spins > 1_000_000 {
            return None;
        }
    }
    let raw = scu.get_temperature_measurement()?;
    Some((i32::from(raw) - 605) * 100 / 205)
}

fn write_str<C, TX, RX>(serial: &mut Serial<C, TX, RX>, text: &str)
where
    C: Deref<Target = hal::pac::usic0_ch0::RegisterBlock>,
{
    for byte in text.bytes() {
        serial.write_blocking(byte);
    }
}

fn write_i32<C, TX, RX>(serial: &mut Serial<C, TX, RX>, value: i32)
where
    C: Deref<Target = hal::pac::usic0_ch0::RegisterBlock>,
{
    let mut magnitude = value.unsigned_abs();
    if value < 0 {
        serial.write_blocking(b'-');
    }
    let mut buf = [0u8; 10];
    let mut index = buf.len();
    loop {
        index -= 1;
        buf[index] = b'0' + (magnitude % 10) as u8;
        magnitude /= 10;
        if magnitude == 0 {
            break;
        }
    }
    for byte in &buf[index..] {
        serial.write_blocking(*byte);
    }
}
