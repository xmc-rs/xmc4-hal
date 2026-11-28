//! I2C master that reads six bytes from slave address 8.
//!
//! Port of the PlatformIO `arduino-wire/master_reader` sketch. Pair it with
//! an I2C slave that answers address 8. Bytes are echoed on the UART.
//!
//! Pins, alternate function 2: `P1.0` TX, `P1.1` RX on USIC0 channel 0,
//! `P1.2` SCL and `P1.3` SDA on USIC0 channel 1.

#![no_std]
#![no_main]

extern crate panic_semihosting;

use cortex_m_rt::entry;
use hal::delay::Delay;
use hal::i2c::I2cMaster;
use hal::pac;
use hal::port::PortExt;
use hal::scu::ScuExt;
use hal::serial::Serial;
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
    let mut serial = Serial::new(
        usic.channel(p.USIC0_CH0),
        port.p1_0.into_alternate_push_pull::<2>(),
        port.p1_1.into_alternate_push_pull::<2>(),
        &clocks,
        9_600.bps(),
    )
    .unwrap();
    let mut i2c = I2cMaster::new(
        usic.channel(p.USIC0_CH1),
        port.p1_2.into_alternate_open_drain::<2>(),
        port.p1_3.into_alternate_open_drain::<2>(),
        &clocks,
        100_000.hz(),
    )
    .unwrap();

    loop {
        let mut buffer = [0u8; 6];
        if i2c.read(SLAVE_ADDRESS, &mut buffer).is_ok() {
            for byte in buffer {
                serial.write_blocking(byte);
            }
        }
        delay.delay_ms(500_u32);
    }
}
