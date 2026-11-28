//! Read a VTI SCP1000 barometric pressure sensor.
//!
//! Port of the PlatformIO `spi/BarometricPressureSensor` sketch. The sensor
//! is programmed for low noise, then each data-ready pulse is printed as
//! degrees Celsius and pascals.
//!
//! Pins, alternate function 2: USIC0 channel 0 `P1.0` SCK, `P1.1` MOSI,
//! `P1.2` MISO; `P1.3` chip select; `P1.4` data ready. USIC0 channel 1
//! `P1.5` TX and `P1.6` RX at 9600 baud.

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
use hal::spi::Spi;
use hal::time::U32Ext;
use hal::usic::UsicExt;
use xmc4_hal as hal;
use xmc4_hal::hal::digital::{InputPin, OutputPin};
use xmc4_hal::hal::spi::SpiBus;

const READ: u8 = 0b1111_1100;
const WRITE: u8 = 0b0000_0010;

#[entry]
fn main() -> ! {
    let cp = cortex_m::Peripherals::take().unwrap();
    let p = pac::Peripherals::take().unwrap();
    let mut scu = p.SCU_CLK.constrain();
    let clocks = scu.cfgr().freeze();
    let mut delay = Delay::new(cp.SYST, &clocks);

    let usic = p.USIC0.constrain(&mut scu);
    let port = p.PORT1.split();
    let mut cs = port.p1_3.into_push_pull_output();
    cs.set_high().ok();
    let mut drdy = port.p1_4.into_floating_input();
    let mut spi = Spi::new(
        usic.channel(p.USIC0_CH0),
        port.p1_0.into_alternate_push_pull::<2>(),
        port.p1_1.into_alternate_push_pull::<2>(),
        port.p1_2.into_floating_input(),
        &clocks,
        1_000_000.hz(),
    )
    .unwrap();
    let mut serial = Serial::new(
        usic.channel(p.USIC0_CH1),
        port.p1_5.into_alternate_push_pull::<2>(),
        port.p1_6.into_alternate_push_pull::<2>(),
        &clocks,
        9_600.bps(),
    )
    .unwrap();

    write_register(&mut spi, &mut cs, 0x02, 0x2D);
    write_register(&mut spi, &mut cs, 0x01, 0x03);
    write_register(&mut spi, &mut cs, 0x03, 0x02);
    delay.delay_ms(100_u32);

    loop {
        write_register(&mut spi, &mut cs, 0x03, 0x0A);
        if drdy.is_high().unwrap_or(false) {
            let temp_data = read_register(&mut spi, &mut cs, 0x21, 2) as i32;
            let whole = temp_data / 20;
            let frac = (temp_data % 20).unsigned_abs() / 2;
            write_str(&mut serial, "Temp[C]=");
            write_i32(&mut serial, whole);
            write_str(&mut serial, ".");
            write_u32(&mut serial, u32::from(frac));

            let pressure_high = read_register(&mut spi, &mut cs, 0x1F, 1) & 0b111;
            let pressure_low = read_register(&mut spi, &mut cs, 0x20, 2);
            let pressure = ((pressure_high << 16) | pressure_low) / 4;
            write_str(&mut serial, "\tPressure [Pa]=");
            write_u32(&mut serial, pressure);
            write_str(&mut serial, "\r\n");
        }
    }
}

fn write_register(spi: &mut impl SpiBus<u8>, cs: &mut impl OutputPin, reg: u8, value: u8) {
    let command = (reg << 2) | WRITE;
    cs.set_low().ok();
    spi.write(&[command, value]).ok();
    cs.set_high().ok();
}

fn read_register(spi: &mut impl SpiBus<u8>, cs: &mut impl OutputPin, reg: u8, bytes: u8) -> u32 {
    let command = (reg << 2) & READ;
    cs.set_low().ok();
    let mut first = [command];
    spi.transfer_in_place(&mut first).ok();
    let mut result = u32::from(transfer(spi, 0));
    if bytes > 1 {
        result = (result << 8) | u32::from(transfer(spi, 0));
    }
    cs.set_high().ok();
    result
}

fn transfer(spi: &mut impl SpiBus<u8>, byte: u8) -> u8 {
    let mut word = [byte];
    spi.transfer_in_place(&mut word).ok();
    word[0]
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

fn write_i32<C, TX, RX>(serial: &mut Serial<C, TX, RX>, value: i32)
where
    C: Deref<Target = hal::pac::usic0_ch0::RegisterBlock>,
{
    if value < 0 {
        serial.write_blocking(b'-');
    }
    write_u32(serial, value.unsigned_abs());
}
