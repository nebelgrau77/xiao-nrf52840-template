#![no_std]
#![no_main]

use defmt::{info, unwrap};
use embassy_executor::Spawner;
use embassy_nrf::gpio::{Level, Output, OutputDrive};
use embassy_time::Timer;
use {defmt_rtt as _, panic_probe as _};

#[embassy_executor::main]
async fn main(spawner: Spawner) {
    let p = embassy_nrf::init(Default::default());
    let led = Output::new(p.P0_03, Level::Low, OutputDrive::Standard);

    spawner.spawn(unwrap!(blink(led, 500)));

    loop {
        info!("hello, world!");        
        Timer::after_millis(2000).await;        
    }
}

#[embassy_executor::task]
async fn blink(mut led: Output<'static>, time_ms: u64) {
    loop {
        led.toggle();
        Timer::after_millis(time_ms).await;
    }
}
