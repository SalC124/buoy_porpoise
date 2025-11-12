#![no_std]
#![no_main]
#![deny(
    clippy::mem_forget,
    reason = "mem::forget is generally not safe to do with esp_hal types, especially those \
    holding buffers for the duration of a data transfer."
)]

use defmt::info;
use embassy_executor::Spawner;
use embassy_time::{Duration, Timer};
use esp_hal::clock::CpuClock;
use esp_hal::timer::timg::TimerGroup;
use esp_radio::ble::controller::BleConnector;
use {esp_backtrace as _, esp_println as _};

// use core::cell::RefCell;
// use critical_section::Mutex;
use embassy_sync::blocking_mutex::raw::CriticalSectionRawMutex;
use embassy_sync::mutex::Mutex;

extern crate alloc;

// This creates a default app-descriptor required by the esp-idf bootloader.
// For more information see: <https://docs.espressif.com/projects/esp-idf/en/stable/esp32/api-reference/system/app_image_format.html#application-description>
esp_bootloader_esp_idf::esp_app_desc!();

static COUNTER: Mutex<CriticalSectionRawMutex, u32> = Mutex::new(0);
static COUNTER_TWO: Mutex<CriticalSectionRawMutex, u32> = Mutex::new(0);

#[esp_rtos::main]
async fn main(spawner: Spawner) -> ! {
    // generator version: 1.0.1

    let config = esp_hal::Config::default().with_cpu_clock(CpuClock::max());
    let peripherals = esp_hal::init(config);

    esp_alloc::heap_allocator!(#[esp_hal::ram(reclaimed)] size: 98768);
    // COEX needs more RAM - so we've added some more
    esp_alloc::heap_allocator!(size: 64 * 1024);

    let timg0 = TimerGroup::new(peripherals.TIMG0);
    esp_rtos::start(timg0.timer0);

    info!("Embassy initialized!");

    let radio_init = esp_radio::init().expect("Failed to initialize Wi-Fi/BLE controller");
    let (mut _wifi_controller, _interfaces) =
        esp_radio::wifi::new(&radio_init, peripherals.WIFI, Default::default())
            .expect("Failed to initialize Wi-Fi controller");
    let _connector = BleConnector::new(&radio_init, peripherals.BT, Default::default());

    spawner.spawn(counter_task()).unwrap();
    spawner.spawn(counter_two_inc_task()).unwrap();

    loop {
        {
            *COUNTER.lock().await += 1;
        }
        Timer::after(Duration::from_millis(1)).await;
    }
}

#[embassy_executor::task]
async fn counter_task() {
    loop {
        Timer::after(Duration::from_secs(1)).await;
        let count = { *COUNTER.lock().await };
        info!("count={}, count_two={}", count, { *COUNTER_TWO.lock().await });
    }
}

#[embassy_executor::task]
async fn counter_two_inc_task() {
    loop {
        {
            Timer::after(Duration::from_millis(500)).await;
            *COUNTER_TWO.lock().await += 1;
        }
    }
}
