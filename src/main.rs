#![no_std]
#![no_main]

use embassy_executor::Spawner;
use embassy_rp::interrupt::typelevel::USBCTRL_IRQ;
use embassy_rp::peripherals::USB;
use embassy_rp::usb::{Driver, Instance, InterruptHandler};
use embassy_rp::{bind_interrupts, i2c, usb};
use embassy_time::{Duration, Timer};
use {defmt_rtt as _, panic_probe as _};

bind_interrupts!(struct Irqs{
USBCTRL_IRQ => InterruptHandler<USB>;
}
);
#[embassy_executor::main]
async fn main(_spawner: Spawner) -> ! {
    let p = embassy_rp::init(Default::default());
    let usb = p.USB;
    let driver = Driver::new(usb, Irqs);
    let sda = p.PIN_26;
    let sclk = p.PIN_27;
    let config = i2c::Config::default();

    let i2c = i2c::I2c::new_blocking(p.I2C1, sclk, sda, config);

    loop {
        defmt::info!("Blink");
        Timer::after(Duration::from_millis(100)).await;
    }
}
