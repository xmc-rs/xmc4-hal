//! Sweep an Analog Devices AD5206 digital potentiometer.
//!
//! Port of the PlatformIO `spi/DigitalPotControl` sketch. Each of the six
//! channels is written from 0 to 255 and back. Chip select is active low.
//! The AD5206 has no MISO pin; `P1.2` is consumed so the SPI driver has an
//! input stage.
//!
//! Pins, alternate function 2 on USIC0 channel 0: `P1.0` SCK, `P1.1` MOSI,
//! `P1.2` MISO, `P1.3` chip select.

#![no_std]
#![no_main]

extern crate panic_semihosting;

use cortex_m_rt::entry;
use hal::delay::Delay;
use hal::pac;
use hal::port::PortExt;
use hal::scu::ScuExt;
use hal::spi::Spi;
use hal::time::U32Ext;
use hal::usic::UsicExt;
use xmc4_hal as hal;
use xmc4_hal::hal::digital::OutputPin;
use xmc4_hal::hal::spi::SpiBus;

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
    let mut spi = Spi::new(
        usic.channel(p.USIC0_CH0),
        port.p1_0.into_alternate_push_pull::<2>(),
        port.p1_1.into_alternate_push_pull::<2>(),
        port.p1_2.into_floating_input(),
        &clocks,
        1_000_000.hz(),
    )
    .unwrap();

    loop {
        for channel in 0..6u8 {
            for level in 0..255u8 {
                digital_pot_write(&mut spi, &mut cs, channel, level);
                delay.delay_ms(10_u32);
            }
            delay.delay_ms(100_u32);
            for level in 0..255u8 {
                digital_pot_write(&mut spi, &mut cs, channel, 255 - level);
                delay.delay_ms(10_u32);
            }
        }
    }
}

fn digital_pot_write(spi: &mut impl SpiBus<u8>, cs: &mut impl OutputPin, channel: u8, value: u8) {
    cs.set_low().ok();
    spi.write(&[channel, value]).ok();
    cs.set_high().ok();
}
