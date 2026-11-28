//! I2C master that writes a counter to slave address 8.
//!
//! Port of the PlatformIO `arduino-wire/master_writer` sketch. Each transfer
//! is the five characters `x is ` followed by the counter byte.
//!
//! Pins, alternate function 2: `P1.2` SCL and `P1.3` SDA on USIC0 channel 0.

#![no_std]
#![no_main]

extern crate panic_semihosting;

use cortex_m_rt::entry;
use hal::delay::Delay;
use hal::i2c::I2cMaster;
use hal::pac;
use hal::port::PortExt;
use hal::scu::ScuExt;
use hal::time::U32Ext;
use hal::usic::UsicExt;
use xmc4_hal as hal;
use xmc4_hal::hal::i2c::I2c;

const SLAVE_ADDRESS: u8 = 8;

#[entry]
fn main() -> ! {
    let cp = cortex_m::Peripherals::take().unwrap();
    let p = pac::Peripherals::take().unwrap();
    let mut scu = p.SCU_CLK.constrain();
    let clocks = scu.cfgr().freeze();
    let mut delay = Delay::new(cp.SYST, &clocks);

    let usic = p.USIC0.constrain(&mut scu);
    let port = p.PORT1.split();
    let mut i2c = I2cMaster::new(
        usic.channel(p.USIC0_CH0),
        port.p1_2.into_alternate_open_drain::<2>(),
        port.p1_3.into_alternate_open_drain::<2>(),
        &clocks,
        100_000.hz(),
    )
    .unwrap();

    let mut counter = 0u8;
    loop {
        let payload = [b'x', b' ', b'i', b's', b' ', counter];
        let _ = i2c.write(SLAVE_ADDRESS, &payload);
        counter = counter.wrapping_add(1);
        delay.delay_ms(500_u32);
    }
}
