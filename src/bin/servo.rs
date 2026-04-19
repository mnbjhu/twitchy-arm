#![no_std]
#![no_main]

use arduino_hal::prelude::*;
use panic_halt as _;

/// SG90 servo sweep test using Timer1 hardware PWM.
///
/// Wiring:
///   SG90 orange (signal) → D9
///   SG90 red (VCC)       → 5V
///   SG90 brown (GND)     → GND

#[arduino_hal::entry]
fn main() -> ! {
    let dp = arduino_hal::Peripherals::take().unwrap();
    let pins = arduino_hal::pins!(dp);

    let mut serial = arduino_hal::default_serial!(dp, pins, 115200);

    // D9 must be set as output for OC1A
    let mut _servo_pin = pins.d9.into_output();

    let tc1 = dp.TC1;

    // Fast PWM, TOP=ICR1 → WGM = 0b1110 (WGM13:12=11, WGM11:10=10)
    // COM1A = match_clear (clear on compare match, set at BOTTOM = non-inverting PWM)
    // Prescaler = /8 → 16MHz/8 = 2MHz tick
    // ICR1 = 40000 → 20ms period (50Hz servo frequency)
    tc1.tccr1a()
        .write(|w| w.com1a().match_clear().wgm1().set(0b10));
    tc1.tccr1b()
        .write(|w| w.wgm1().set(0b11).cs1().prescale_8());
    tc1.icr1().write(|w| w.set(40_000));
    tc1.ocr1a().write(|w| w.set(3000)); // start at 90°

    ufmt::uwriteln!(&mut serial, "Servo sweep test (hardware PWM)\r").unwrap_infallible();

    loop {
        tc1.ocr1a().write(|w| w.set(1000)); // 0.5ms
        arduino_hal::delay_ms(1000);

        tc1.ocr1a().write(|w| w.set(5000)); // 1.5ms
        arduino_hal::delay_ms(1000);
    }
}
