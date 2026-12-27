//! PlayCube USB dongle (ESP32-S3 Super Mini) for PCs without Bluetooth.
//! ESP-NOW from the cube -> USB HID media keys + CDC serial events for the host app.
//! To the PC it looks exactly like the cube's wired mode (same VID/PID and reports).
//!
//! Pairing: with no paired cube, or with BOOT held while plugging in, the dongle offers
//! itself for 60 s. Wake the cube in that window and they pair.
#![no_std]
#![no_main]

#[path = "../../firmware/src/store.rs"]
mod store;
#[path = "../../firmware/src/usb.rs"]
mod usb;

use core::sync::atomic::{AtomicBool, AtomicU8, Ordering};

use embassy_executor::Spawner;
use embassy_futures::select::{select, Either};
use embassy_sync::blocking_mutex::raw::CriticalSectionRawMutex as Raw;
use embassy_sync::pubsub::PubSubChannel;
use embassy_time::{Duration, Instant, Timer};
use esp_backtrace as _;
use esp_hal::clock::CpuClock;
use esp_hal::gpio::{Input, InputConfig, Pull};
use esp_hal::timer::timg::TimerGroup;
use esp_radio::esp_now::{EspNowWifiInterface, PeerInfo, BROADCAST_ADDRESS};
use esp_radio::wifi::WifiMode;
use protocol::{Action, Config, NOW_ACTION, NOW_BATTERY, NOW_MAGIC, NOW_OFFER, NOW_PAIR_ACK, NOW_PAIR_REQ};
use static_cell::StaticCell;

esp_bootloader_esp_idf::esp_app_desc!();

// Names the shared usb.rs expects from its crate.
pub static ACTIONS: PubSubChannel<Raw, Action, 8, 1, 1> = PubSubChannel::new();
pub static USB_ON: AtomicBool = AtomicBool::new(false);
/// Cube's battery %, relayed to the host app over serial by usb.rs.
pub static BATTERY: AtomicU8 = AtomicU8::new(100);
/// Seek step from the last frame; the cube owns the real config.
static SEEK: AtomicU8 = AtomicU8::new(10);
pub fn config() -> Config {
    Config { seek_secs: SEEK.load(Ordering::Relaxed), ..Config::DEFAULT }
}

const PAIR_WINDOW: Duration = Duration::from_secs(60);

#[esp_rtos::main]
async fn main(spawner: Spawner) -> ! {
    let p = esp_hal::init(esp_hal::Config::default().with_cpu_clock(CpuClock::max()));
    esp_alloc::heap_allocator!(size: 64 * 1024);
    let timg0 = TimerGroup::new(p.TIMG0);
    esp_rtos::start(timg0.timer0);

    store::init(p.FLASH).await;
    let mut buf = [0u8; 64];
    let mut cube: Option<[u8; 6]> = store::load(store::KEY_PEER, &mut buf).await.and_then(|d| d.try_into().ok());
    let boot = Input::new(p.GPIO0, InputConfig::default().with_pull(Pull::Up));
    let mut pair_until = if cube.is_none() || boot.is_low() { Instant::now() + PAIR_WINDOW } else { Instant::now() };

    spawner.must_spawn(usb::run(p.USB0, p.GPIO20, p.GPIO19));

    static RADIO: StaticCell<esp_radio::Controller<'static>> = StaticCell::new();
    let radio = RADIO.init(esp_radio::init().expect("radio init"));
    let (mut ctrl, ifaces) = esp_radio::wifi::new(radio, p.WIFI, Default::default()).expect("wifi");
    ctrl.set_mode(WifiMode::Sta).expect("sta");
    ctrl.start_async().await.expect("wifi start");
    let mut now = ifaces.esp_now;
    let _ = now.set_channel(1);
    let publisher = ACTIONS.immediate_publisher();

    loop {
        let pairing = Instant::now() < pair_until;
        // While pairing, wake every 200 ms to send an offer; otherwise just wait for frames.
        let wait = if pairing { Duration::from_millis(200) } else { Duration::from_secs(3600) };
        match select(now.receive_async(), Timer::after(wait)).await {
            Either::Second(()) => {
                if pairing {
                    let _ = now.send_async(&BROADCAST_ADDRESS, &[NOW_MAGIC, NOW_OFFER]).await;
                }
            }
            Either::First(r) => {
                let from = r.info.src_address;
                match r.data() {
                    &[NOW_MAGIC, NOW_PAIR_REQ] if pairing => {
                        if !now.peer_exists(&from) {
                            let _ = now.add_peer(PeerInfo {
                                interface: EspNowWifiInterface::Sta,
                                peer_address: from,
                                lmk: None,
                                channel: None,
                                encrypt: false,
                            });
                        }
                        let _ = now.send_async(&from, &[NOW_MAGIC, NOW_PAIR_ACK]).await;
                        store::save(store::KEY_PEER, &from).await;
                        cube = Some(from);
                        pair_until = Instant::now();
                    }
                    // Only the paired cube may press keys on this PC.
                    &[NOW_MAGIC, NOW_ACTION, a, seek] if Some(from) == cube => {
                        if let Some(a) = Action::from_u8(a) {
                            SEEK.store(seek, Ordering::Relaxed);
                            publisher.publish_immediate(a);
                        }
                    }
                    &[NOW_MAGIC, NOW_BATTERY, pct] if Some(from) == cube => {
                        BATTERY.store(pct.min(100), Ordering::Relaxed);
                    }
                    _ => {}
                }
            }
        }
    }
}
