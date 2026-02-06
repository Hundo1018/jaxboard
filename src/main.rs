//! Blinks the LED on a Pico board
//!
//! This will blink an LED attached to GP25, which is the pin the Pico uses for the on-board LED.
#![no_std]
#![no_main]

use bsp::entry;
use defmt::*;
use defmt_rtt as _;
use embedded_hal::digital::{InputPin, OutputPin};
use panic_probe as _;

// Provide an alias for our BSP so we can switch targets quickly.
// Uncomment the BSP you included in Cargo.toml, the rest of the code does not need to change.
use rp_pico as bsp;
// use sparkfun_pro_micro_rp2040 as bsp;

use bsp::hal::{
    clocks::{Clock, init_clocks_and_plls},
    pac,
    sio::Sio,
    watchdog::Watchdog,
};

// Some hid(usb) import.
use rp_pico::hal::usb::UsbBus;
use usb_device::{bus::UsbBusAllocator, prelude::*};
use usbd_hid::{
    descriptor::{KeyboardReport, SerializedDescriptor},
    hid_class::HIDClass,
};

fn scan_matrix(
    rows: [&mut dyn OutputPin<Error = core::convert::Infallible>; 2],
    cols: [&mut dyn InputPin<Error = core::convert::Infallible>; 2],
) -> [[bool; 2]; 2] {
    let mut state = [[false; 2]; 2];
    // 一次只pull high 一個 row
    for r in 0..2 {
        rows[r].set_high().ok();
        // 讀col是不是被 拉高
        for c in 0..2 {
            state[r][c] = cols[c].is_high().unwrap_or(false);
        }
        // 讀完reset 回 0
        rows[r].set_low().ok();
    }

    state
}

#[entry]
fn main() -> ! {
    info!("Program start");
    let mut pac = pac::Peripherals::take().unwrap();
    let core = pac::CorePeripherals::take().unwrap();
    let mut watchdog = Watchdog::new(pac.WATCHDOG);
    let sio = Sio::new(pac.SIO);

    // External high-speed crystal on the pico board is 12Mhz
    let external_xtal_freq_hz = 12_000_000u32;
    let clocks = init_clocks_and_plls(
        external_xtal_freq_hz,
        pac.XOSC,
        pac.CLOCKS,
        pac.PLL_SYS,
        pac.PLL_USB,
        &mut pac.RESETS,
        &mut watchdog,
    )
    .ok()
    .unwrap();

    let mut delay = cortex_m::delay::Delay::new(core.SYST, clocks.system_clock.freq().to_Hz());

    let pins = bsp::Pins::new(
        pac.IO_BANK0,
        pac.PADS_BANK0,
        sio.gpio_bank0,
        &mut pac.RESETS,
    );

    // Rows Output

    let mut row0 = pins.gpio3.into_push_pull_output();
    let mut row1 = pins.gpio7.into_push_pull_output();

    // Cols Input Pull Down
    let mut col0 = pins.gpio2.into_pull_down_input();
    let mut col1 = pins.gpio6.into_pull_down_input();

    // Default to Pull Down
    row0.set_low().ok();
    row1.set_low().ok();

    // Create a usb_bus
    let usb_bus = UsbBusAllocator::new(UsbBus::new(
        pac.USBCTRL_REGS,
        pac.USBCTRL_DPRAM,
        clocks.usb_clock,
        true,
        &mut pac.RESETS,
    ));

    // Create HID Keyboard
    let mut hid = HIDClass::new(&usb_bus, KeyboardReport::desc(), 10);
    // Product Info
    let mut sd = StringDescriptors::new(LangID::EN)
        .manufacturer("Hundo")
        .product("Jaxboard");
    // Create USB Device
    let mut usb_dev = UsbDeviceBuilder::new(&usb_bus, UsbVidPid(0xCafe, 0x4000))
        .strings(&[sd])
        .expect("failed to set strings")
        .build();

    let mut tick: u32 = 0;

    const KEYMAP: [[u8; 2]; 2] = [
        [0x04, 0x05], // A, B
        [0x06, 0x07], // C, D
    ];

    let mut last_state = [[false; 2]; 2];

    loop {
        // 一定要一直 poll
        if usb_dev.poll(&mut [&mut hid]) {
            let state = scan_matrix([&mut row0, &mut row1], [&mut col0, &mut col1]);
            // 6
            let mut keycodes = [0u8; 6];
            let mut idx = 0;

            for r in 0..2 {
                for c in 0..2 {
                    if state[r][c] {
                        keycodes[idx] = KEYMAP[r][c];
                        idx += 1;
                    }
                }
            }

            if state != last_state {
                let report = KeyboardReport {
                    modifier: 0,
                    reserved: 0,
                    leds: 0,
                    keycodes,
                };
                hid.push_input(&report).ok();
                last_state = state;
            }
        }
    }
}

// End of file
