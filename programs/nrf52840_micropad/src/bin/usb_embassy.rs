#![no_std]
#![no_main]

use core::sync::atomic::{AtomicBool, Ordering};

use defmt::*;
use embassy_executor::Spawner;
use embassy_futures::join::join;
use embassy_nrf::bind_interrupts;
use embassy_nrf::gpio::{Input, Level, Output, OutputDrive, Pull};
use embassy_nrf::peripherals::USBD;
use embassy_nrf::usb::vbus_detect::{self, HardwareVbusDetect};
use embassy_nrf::usb::{Driver, InterruptHandler};
use embassy_usb::class::hid::{HidReaderWriter, ReportId, RequestHandler, State};
use embassy_usb::control::OutResponse;
use embassy_usb::{Builder, Config, Handler};
use usbd_hid::descriptor::{KeyboardReport, SerializedDescriptor};
use {defmt_rtt as _, panic_probe as _};

bind_interrupts!(struct Irqs {
    USBD => InterruptHandler<USBD>;
    CLOCK_POWER => vbus_detect::InterruptHandler;
});

#[embassy_executor::main]
async fn main(_spawner: Spawner) {
    // USB needs the external 32 MHz crystal, so start it with the chip
    let mut chip_config = embassy_nrf::config::Config::default();
    chip_config.hfclk_source = embassy_nrf::config::HfclkSource::ExternalXtal;
    let p = embassy_nrf::init(chip_config);
    //setting up keyboard matrix and indicator led
    let mut columns = [
        Output::new(p.P0_17, Level::Low, OutputDrive::Standard),
        Output::new(p.P0_20, Level::Low, OutputDrive::Standard),
        Output::new(p.P0_22, Level::Low, OutputDrive::Standard),
    ];
    let mut rows = [
        Input::new(p.P0_24, Pull::Down),
        Input::new(p.P1_00, Pull::Down),
        Input::new(p.P0_11, Pull::Down),
    ];
    let mut led: Output<'_> = Output::new(p.P0_15, Level::Low, OutputDrive::Standard);

    // Create the driver, from the HAL.
    let driver = Driver::new(p.USBD, Irqs, HardwareVbusDetect::new(Irqs));

    // Create embassy-usb Config
    let mut config = Config::new(0xc0de, 0xcafe);
    config.manufacturer = Some("Dreamy Jy");
    config.product = Some("HID keyboard example");
    config.serial_number = Some("12345678");
    config.max_power = 100;
    config.max_packet_size_0 = 64;

    // Create embassy-usb DeviceBuilder using the driver and config.
    // It needs some buffers for building the descriptors.
    let mut config_descriptor = [0; 256];
    let mut bos_descriptor = [0; 256];
    // You can also add a Microsoft OS descriptor.
    let mut msos_descriptor = [0; 256];
    let mut control_buf = [0; 64];
    let mut request_handler = MyRequestHandler {};
    let mut device_handler = MyDeviceHandler::new();

    let mut state = State::new();

    let mut builder = Builder::new(
        driver,
        config,
        &mut config_descriptor,
        &mut bos_descriptor,
        &mut msos_descriptor,
        &mut control_buf,
    );

    builder.handler(&mut device_handler);

    // Create classes on the builder.
    let config = embassy_usb::class::hid::Config {
        report_descriptor: KeyboardReport::desc(),
        request_handler: None,
        poll_ms: 60,
        max_packet_size: 64,
    };
    let hid = HidReaderWriter::<_, 1, 8>::new(&mut builder, &mut state, config);

    // Build the builder.
    let mut usb = builder.build();

    // Run the USB device.
    let usb_fut = usb.run();

    let (reader, mut writer) = hid.split();

    // Do stuff with the class!
    let in_fut = async {
        loop {
            info!("Starting Matrix Scanning");
            for (col_i, column) in columns.iter_mut().enumerate() {
                column.set_high();
                info!("Scanning Column {}", col_i);
                for (row_i, row) in rows.iter_mut().enumerate() {
                    info!("\tScanning Row {}", row_i);
                    if row.is_high() {
                        led.set_high();
                        let pressed: KeyboardReport;
                        match (col_i, row_i) {
                            (0, 0) => {
                                pressed = KeyboardReport {
                                    // 7
                                    keycodes: [36, 0, 0, 0, 0, 0],
                                    leds: 0,
                                    modifier: 0,
                                    reserved: 0,
                                };
                            }
                            (0, 1) => {
                                pressed = KeyboardReport {
                                    // 4
                                    keycodes: [33, 0, 0, 0, 0, 0],
                                    leds: 0,
                                    modifier: 0,
                                    reserved: 0,
                                };
                            }
                            (0, 2) => {
                                pressed = KeyboardReport {
                                    // 1
                                    keycodes: [30, 0, 0, 0, 0, 0],
                                    leds: 0,
                                    modifier: 0,
                                    reserved: 0,
                                };
                            }
                            (1, 0) => {
                                pressed = KeyboardReport {
                                    // 8
                                    keycodes: [37, 0, 0, 0, 0, 0],
                                    leds: 0,
                                    modifier: 0,
                                    reserved: 0,
                                };
                            }
                            (1, 1) => {
                                pressed = KeyboardReport {
                                    // 5
                                    keycodes: [34, 0, 0, 0, 0, 0],
                                    leds: 0,
                                    modifier: 0,
                                    reserved: 0,
                                };
                            }
                            (1, 2) => {
                                pressed = KeyboardReport {
                                    // 2
                                    keycodes: [31, 0, 0, 0, 0, 0],
                                    leds: 0,
                                    modifier: 0,
                                    reserved: 0,
                                };
                            }
                            (2, 0) => {
                                pressed = KeyboardReport {
                                    // 9
                                    keycodes: [38, 0, 0, 0, 0, 0],
                                    leds: 0,
                                    modifier: 0,
                                    reserved: 0,
                                };
                            }
                            (2, 1) => {
                                pressed = KeyboardReport {
                                    // 6
                                    keycodes: [35, 0, 0, 0, 0, 0],
                                    leds: 0,
                                    modifier: 0,
                                    reserved: 0,
                                };
                            }
                            (2, 2) => {
                                pressed = KeyboardReport {
                                    // 3
                                    keycodes: [32, 0, 0, 0, 0, 0],
                                    leds: 0,
                                    modifier: 0,
                                    reserved: 0,
                                };
                            }
                            _ => {
                                pressed = KeyboardReport {
                                    keycodes: [0, 0, 0, 0, 0, 0],
                                    leds: 0,
                                    modifier: 0,
                                    reserved: 0,
                                };
                            } // the compiler should know that this is unreachable
                        }
                        match writer.write_serialize(&pressed).await {
                            Ok(()) => {}
                            Err(e) => warn!("Failed to send report: {:?}", e),
                        };

                        row.wait_for_low().await;
                        info!("Key released");
                        let report = KeyboardReport {
                            keycodes: [0, 0, 0, 0, 0, 0],
                            leds: 0,
                            modifier: 0,
                            reserved: 0,
                        };
                        match writer.write_serialize(&report).await {
                            Ok(()) => {}
                            Err(e) => warn!("Failed to send report: {:?}", e),
                        };
                        led.set_low();
                    }
                }
                column.set_low();
            }
        }
    };

    let out_fut = async {
        reader.run(false, &mut request_handler).await;
    };

    // Run everything concurrently.
    // If we had made everything `'static` above instead, we could do this using separate tasks instead.
    join(usb_fut, join(in_fut, out_fut)).await;
}

struct MyRequestHandler {}

impl RequestHandler for MyRequestHandler {
    fn get_report(&mut self, id: ReportId, _buf: &mut [u8]) -> Option<usize> {
        info!("Get report for {:?}", id);
        None
    }

    fn set_report(&mut self, id: ReportId, data: &[u8]) -> OutResponse {
        info!("Set report for {:?}: {=[u8]}", id, data);
        OutResponse::Accepted
    }

    fn set_idle_ms(&mut self, id: Option<ReportId>, dur: u32) {
        info!("Set idle rate for {:?} to {:?}", id, dur);
    }

    fn get_idle_ms(&mut self, id: Option<ReportId>) -> Option<u32> {
        info!("Get idle rate for {:?}", id);
        None
    }
}

struct MyDeviceHandler {
    configured: AtomicBool,
}

impl MyDeviceHandler {
    fn new() -> Self {
        MyDeviceHandler {
            configured: AtomicBool::new(false),
        }
    }
}

impl Handler for MyDeviceHandler {
    fn enabled(&mut self, enabled: bool) {
        self.configured.store(false, Ordering::Relaxed);
        if enabled {
            info!("Device enabled");
        } else {
            info!("Device disabled");
        }
    }

    fn reset(&mut self) {
        self.configured.store(false, Ordering::Relaxed);
        info!("Bus reset, the Vbus current limit is 100mA");
    }

    fn addressed(&mut self, addr: u8) {
        self.configured.store(false, Ordering::Relaxed);
        info!("USB address set to: {}", addr);
    }

    fn configured(&mut self, configured: bool) {
        self.configured.store(configured, Ordering::Relaxed);
        if configured {
            info!(
                "Device configured, it may now draw up to the configured current limit from Vbus."
            )
        } else {
            info!("Device is no longer configured, the Vbus current limit is 100mA.");
        }
    }
}
