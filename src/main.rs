//! Blinks the LED on a Pico board
//!
//! This will blink an LED attached to GP25, which is the pin the Pico uses for the on-board LED.
#![no_std]
#![no_main]

use bsp::entry;
use defmt::*;
use defmt_rtt as _;
use embedded_hal::digital::OutputPin;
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

    let mut pressed = false;
    let mut tick: u32 = 0;
    loop {
        // 一定要一直 poll
        if usb_dev.poll(&mut [&mut hid]) {
            tick += 1;

            // 大約 1 秒（依 CPU 速度調整）
            if tick > 100_000 {
                tick = 0;

                let report = if !pressed {
                    KeyboardReport {
                        modifier: 0,
                        reserved: 0,
                        leds: 0,
                        keycodes: [0x04, 0, 0, 0, 0, 0], // 'A'
                    }
                } else {
                    KeyboardReport {
                        modifier: 0,
                        reserved: 0,
                        leds: 0,
                        keycodes: [0, 0, 0, 0, 0, 0],
                    }
                };

                hid.push_input(&report).ok();
                pressed = !pressed;
            }
        }
    }
}

// End of file
