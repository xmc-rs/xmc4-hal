//! RTC alarm that prints when the compare time is reached.
//!
//! Port of the PlatformIO `rtc/AlarmRTC` sketch. Time starts at 16:00:00 on
//! 25 September 2015 (year 15) and the alarm is 16:00:10 the same day.
//! `P1.0` is USIC0 channel 0 TX and `P1.1` is RX, alternate function 2.

#![no_std]
#![no_main]

extern crate panic_semihosting;
use core::ops::Deref;

use cortex_m_rt::entry;
use hal::delay::Delay;
use hal::pac;
use hal::port::PortExt;
use hal::rtc::{Alarm, Event, Month, Time, Weekday};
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
    let tx = port.p1_0.into_alternate_push_pull::<2>();
    let rx = port.p1_1.into_alternate_push_pull::<2>();
    let mut serial = Serial::new(usic.channel(p.USIC0_CH0), tx, rx, &clocks, 9_600.bps()).unwrap();

    let rtc = hal::rtc::Rtc::new(p.RTC);
    rtc.enable();
    rtc.set_time_std_format(Time {
        second: 0,
        minute: 0,
        hour: 16,
        day: 25,
        weekday: Weekday::Friday,
        month: Month::September,
        year: 15,
    });
    rtc.set_alarm_std_format(Alarm {
        second: 10,
        minute: 0,
        hour: 16,
        day: 25,
        month: Month::September,
        year: 15,
    });
    rtc.enable_event(Event::Alarm);
    rtc.start();

    loop {
        let time = rtc.get_time_std_format();
        write_u8_2(&mut serial, time.hour);
        write_str(&mut serial, ":");
        write_u8_2(&mut serial, time.minute);
        write_str(&mut serial, ":");
        write_u8_2(&mut serial, time.second);
        write_str(&mut serial, "\r\n");

        if rtc.get_event_status() & u32::from(Event::Alarm) != 0 {
            rtc.clear_event(Event::Alarm);
            write_str(&mut serial, "Alarm Match!\r\n");
        }
        delay.delay_ms(1_000_u32);
    }
}

fn write_str<C, TX, RX>(serial: &mut Serial<C, TX, RX>, text: &str)
where
    C: Deref<Target = hal::pac::usic0_ch0::RegisterBlock>,
{
    for byte in text.bytes() {
        serial.write_blocking(byte);
    }
}

fn write_u8_2<C, TX, RX>(serial: &mut Serial<C, TX, RX>, value: u8)
where
    C: Deref<Target = hal::pac::usic0_ch0::RegisterBlock>,
{
    serial.write_blocking(b'0' + value / 10);
    serial.write_blocking(b'0' + value % 10);
}
