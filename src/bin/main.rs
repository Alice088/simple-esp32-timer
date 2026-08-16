#![no_std]
#![no_main]
#![deny(
    clippy::mem_forget,
    reason = "mem::forget is generally not safe to do with esp_hal types, especially those \
    holding buffers for the duration of a data transfer."
)]
#![deny(clippy::large_stack_frames)]
use core::time;

use embedded_graphics::framebuffer::{Framebuffer, buffer_size};
use embedded_graphics::mono_font::MonoTextStyle;
use embedded_graphics::mono_font::ascii::{FONT_6X10, FONT_7X13_ITALIC};
use embedded_graphics::pixelcolor::BinaryColor;
use embedded_graphics::text::{Alignment, Text};
use esp_backtrace as _;
use esp_hal::clock::CpuClock;
use esp_hal::delay::Delay;
use esp_hal::i2c::master as i2c;
use esp_hal::time::{Duration, Instant};
use esp_hal::{delay, main};
use esp_println as _;
esp_bootloader_esp_idf::esp_app_desc!();
use core::fmt::Write;
use embedded_graphics as gph;
use embedded_graphics::prelude::*;
use heapless::String;
use ssd1306::rotation::DisplayRotation;
use ssd1306::size::DisplaySize128x64;
use ssd1306::{I2CDisplayInterface, prelude::*};

#[allow(
    clippy::large_stack_frames,
    reason = "it's not unusual to allocate larger buffers etc. in main"
)]
#[main]
fn main() -> ! {
    let config = esp_hal::Config::default().with_cpu_clock(CpuClock::max());
    let _peripherals = esp_hal::init(config);

    let i2c = i2c::I2c::new(_peripherals.I2C0, i2c::Config::default())
        .unwrap()
        .with_scl(_peripherals.GPIO22)
        .with_sda(_peripherals.GPIO21);

    let interface = I2CDisplayInterface::new(i2c);
    let mut display = ssd1306::Ssd1306::new(interface, DisplaySize128x64, DisplayRotation::Rotate0)
        .into_buffered_graphics_mode();

    display.init();

    let style = MonoTextStyle::new(&FONT_7X13_ITALIC, BinaryColor::On);

    let start = Instant::now();
    let hello = "Hello, World!";
    let mut str: String<32> = String::new();
    let d = Delay::new();
    let mut tens = 0 as u8;
    let mut secs = 0 as u8;
    loop {
        str.clear();

        if secs == 10 {
            tens += 1;
            secs = 0;
        }
        write!(str, "{} ({}{})", hello, tens, secs).unwrap();

        display.clear(BinaryColor::Off).unwrap();

        let txt = Text::with_alignment(str.as_str(), Point::new(64, 32), style, Alignment::Center);

        txt.draw(&mut display).unwrap();
        display.flush().unwrap();

        if tens == 1 && secs == 5 {
            display.clear(BinaryColor::Off).unwrap();
            let txt =
                Text::with_alignment("FINISH!", Point::new(64, 32), style, Alignment::Center);
            txt.draw(&mut display).unwrap();
            display.flush().unwrap();

            d.delay_millis(1000);
            display.set_display_on(false).unwrap()
        }

        secs += 1;
        d.delay_millis(1000);
    }
}
