#![no_std]
#![no_main]

use embassy_nrf::gpio::{Input, Level, Output, OutputDrive, Pull};
use embassy_time::{Duration, block_for};
use {defmt_rtt as _, panic_probe as _};

#[cortex_m_rt::entry]
fn main() -> ! {
    let p = embassy_nrf::init(Default::default());
    let mut columns = [
        Output::new(p.P0_17, Level::Low, OutputDrive::Standard),
        Output::new(p.P0_20, Level::Low, OutputDrive::Standard),
        Output::new(p.P0_22, Level::Low, OutputDrive::Standard),
    ];
    let rows = [
        Input::new(p.P0_24, Pull::Down),
        Input::new(p.P1_00, Pull::Down),
        Input::new(p.P0_11, Pull::Down),
    ];
    let mut led: Output<'_> = Output::new(p.P0_15, Level::Low, OutputDrive::Standard);

    loop {
        for (_i_index, column) in columns.iter_mut().enumerate() {
            column.set_high();
            for (_j_index, row) in rows.iter().enumerate() {
                if row.is_high() {
                    led.set_high();
                    block_for(Duration::from_millis(25));
                    led.set_low();
                }
            }
            column.set_low();
        }
    }
}
