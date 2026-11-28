//! Blink, then sleep until the next SysTick after an RTC alarm.
//!
//! Port of the PlatformIO `device-control/SleepModeXMC4700` sketch. USB is
//! gated in sleep and the CCU and watchdog clocks stay on, matching that
//! sketch's `CCU_ON` / `WDT_ON` / `USB_OFF` selection. The alarm at 16:00:05
//! enters sleep; a second alarm at 16:00:20 is the wake deadline. SysTick
//! is what actually brings the core back, because this example does not
//! claim a device-specific RTC interrupt vector.
//!
//! `P1.0` is the LED. `P1.1` / `P1.2` are USIC0 channel 0 TX / RX at 9600 baud.

#![no_std]
#![no_main]

extern crate panic_semihosting;
use core::ops::Deref;

use cortex_m_rt::{entry, exception};
use hal::delay::Delay;
use hal::pac;
use hal::port::PortExt;
use hal::rtc::{Alarm, Event, Month, Time, WakeupEvent, Weekday};
use hal::scu::ScuExt;
use hal::serial::Serial;
use hal::time::U32Ext;
use hal::usic::UsicExt;
use xmc4_hal as hal;
use xmc4_hal::hal::digital::OutputPin;

#[exception]
fn SysTick() {}

#[entry]
fn main() -> ! {
    let mut cp = cortex_m::Peripherals::take().unwrap();
    cp.SCB.clear_sleepdeep();
    let mut syst = cp.SYST;
    syst.enable_interrupt();

    let p = pac::Peripherals::take().unwrap();
    let mut scu = p.SCU_CLK.constrain();
    let clocks = scu.cfgr().freeze();
    scu.configure_sleep(false, true, true);
    let mut delay = Delay::from_hz(syst, clocks.cpu());

    let usic = p.USIC0.constrain(&mut scu);
    let port = p.PORT1.split();
    let mut led = port.p1_0.into_push_pull_output();
    let mut serial = Serial::new(
        usic.channel(p.USIC0_CH0),
        port.p1_1.into_alternate_push_pull::<2>(),
        port.p1_2.into_alternate_push_pull::<2>(),
        &clocks,
        9_600.bps(),
    )
    .unwrap();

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
    rtc.set_alarm_std_format(alarm(5));
    rtc.enable_event(Event::Alarm);
    rtc.enable_hibernation_wake_up(WakeupEvent::Alarm);
    rtc.start();

    // 0 active, 1 alarm seen, 2 asleep until the wake alarm.
    let mut state = 0u8;
    loop {
        led.set_high().ok();
        delay.delay_ms(100_u32);
        led.set_low().ok();
        delay.delay_ms(100_u32);

        if rtc.get_event_status() & u32::from(Event::Alarm) == 0 {
            continue;
        }
        rtc.clear_event(Event::Alarm);
        if state == 0 {
            rtc.set_alarm_std_format(alarm(20));
            write_str(&mut serial, "Entering sleep mode\r\n");
            delay.delay_ms(100_u32);
            state = 2;
            cortex_m::asm::wfi();
            write_str(&mut serial, "Woke up\r\n");
        }
    }
}

fn alarm(second: u8) -> Alarm {
    Alarm {
        second,
        minute: 0,
        hour: 16,
        day: 25,
        month: Month::September,
        year: 15,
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
