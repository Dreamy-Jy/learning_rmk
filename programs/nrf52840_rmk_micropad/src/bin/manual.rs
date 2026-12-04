#![no_std]
#![no_main]

use embassy_executor::Spawner;
use embassy_nrf::{
    self as _, bind_interrupts,
    config::{Config, HfclkSource},
    gpio::{Input, Level, Output, OutputDrive, Pull},
    nvmc::Nvmc,
    peripherals::USBD,
    usb::{
        vbus_detect::{self, HardwareVbusDetect},
        Driver, InterruptHandler,
    },
};
use rmk::{
    config::{BehaviorConfig, DeviceConfig, PositionalConfig, RmkConfig, StorageConfig, VialConfig},
    debounce::default_debouncer::DefaultDebouncer,
    host::HostService,
    initialize_keymap_and_storage, k,
    keyboard::Keyboard,
    matrix::Matrix,
    run_all,
    storage::async_flash_wrapper,
    usb::UsbTransport,
    KeymapData,
};
use {defmt_rtt as _, panic_probe as _};

// VIAL_KEYBOARD_ID and VIAL_KEYBOARD_DEF: build.rs makes them from vial.json
include!(concat!(env!("OUT_DIR"), "/config_generated.rs"));

bind_interrupts!(
    struct Irqs {
        USBD => InterruptHandler<USBD>;
        CLOCK_POWER => vbus_detect::InterruptHandler;
    }
);

const COLUMNS: usize = 3;
const ROWS: usize = 3;
// const LAYERS: usize = 1;

#[embassy_executor::main]
async fn main(_s: Spawner) {
    // initialize physical chip
    // USB needs the external 32 MHz crystal, so start it with the chip
    let mut nrf52840_config = Config::default();
    nrf52840_config.hfclk_source = HfclkSource::ExternalXtal;
    let nrf52840_peri = embassy_nrf::init(nrf52840_config);
    let phy_columns = [
        Output::new(nrf52840_peri.P0_17, Level::Low, OutputDrive::Standard),
        Output::new(nrf52840_peri.P0_20, Level::Low, OutputDrive::Standard),
        Output::new(nrf52840_peri.P0_22, Level::Low, OutputDrive::Standard),
    ];
    let phy_rows = [
        Input::new(nrf52840_peri.P0_24, Pull::Down),
        Input::new(nrf52840_peri.P1_00, Pull::Down),
        Input::new(nrf52840_peri.P0_11, Pull::Down),
    ];
    let phy_usb = Driver::new(nrf52840_peri.USBD, Irqs, HardwareVbusDetect::new(Irqs));
    let phy_flash = async_flash_wrapper(Nvmc::new(nrf52840_peri.NVMC));
    let _led = Output::new(nrf52840_peri.P0_15, Level::High, OutputDrive::Standard);

    // Initialize Keyboard firmware
    let kb_device_config = DeviceConfig {
        vid: 0x4c4b,
        pid: 0x4643,
        manufacturer: "Dreamy Jy",
        product_name: "Simple Micro Pad",
        serial_number: "vial:f64c2b3c:000001",
    };
    let mut key_map = KeymapData::new([[
        [k!(Kp7), k!(Kp8), k!(Kp9)],
        [k!(Kp4), k!(Kp5), k!(Kp6)],
        [k!(Kp1), k!(Kp2), k!(Kp3)],
    ]]);
    let mut kb_behavior_config = BehaviorConfig::default();
    let kb_positional_config = PositionalConfig::default();
    // The nice!nano bootloader keeps its settings in the last flash pages,
    // so the keyboard storage starts at 640K and not at the end of flash
    let kb_storage_config = StorageConfig {
        start_addr: 0xA0000,
        ..Default::default()
    };
    let (kb_key_map, mut kb_storage) = initialize_keymap_and_storage(
        &mut key_map,
        phy_flash,
        &kb_storage_config,
        &mut kb_behavior_config,
        &kb_positional_config,
    )
    .await;

    let debouncer = DefaultDebouncer::new();
    // `true` = col2row: the columns are outputs and the rows are inputs
    let mut key_matrix = Matrix::<_, _, _, ROWS, COLUMNS, true>::new(phy_rows, phy_columns, debouncer);
    let mut keyboard = Keyboard::new(&kb_key_map);

    let rmk_config = RmkConfig {
        device_config: kb_device_config,
        // Hold the keys at (row 0, column 0) and (row 1, column 1) to unlock Vial
        vial_config: VialConfig::new(VIAL_KEYBOARD_ID, VIAL_KEYBOARD_DEF, &[(0, 0), (1, 1)]),
        storage_config: kb_storage_config,
    };
    let kb_host_service = HostService::new(&kb_key_map, &rmk_config);
    let mut kb_usb = UsbTransport::new(phy_usb, rmk_config.device_config).with_host_service(&kb_host_service);

    run_all!(key_matrix, kb_storage, kb_usb, keyboard).await;
}
