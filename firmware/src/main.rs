//! PlayCube firmware (Seeed XIAO ESP32-S3).
//! Buttons -> protocol::Pad -> Action -> published to BLE slots, USB and the ESP-NOW dongle link.
#![no_std]
#![no_main]

mod ble;
mod espnow;
mod store;
mod usb;

use core::cell::Cell;
use core::sync::atomic::{AtomicBool, AtomicU8, Ordering};

use embassy_executor::Spawner;
use embassy_sync::blocking_mutex::{raw::CriticalSectionRawMutex as Raw, Mutex as BlockingMutex};
use embassy_sync::pubsub::PubSubChannel;
use embassy_time::{Duration, Instant, Ticker, Timer};
use esp_backtrace as _;
use esp_hal::analog::adc::{Adc, AdcConfig, AdcPin, Attenuation};
use esp_hal::clock::CpuClock;
use esp_hal::gpio::{Input, InputConfig, Level, Output, OutputConfig, Pull, RtcPin, RtcPinWithResistors};
use esp_hal::peripherals::{ADC1, GPIO7, LPWR};
use esp_hal::rtc_cntl::sleep::{Ext1WakeupSource, WakeupLevel};
use esp_hal::rtc_cntl::Rtc;
use esp_hal::timer::timg::TimerGroup;
use esp_hal::Blocking;
use esp_hal::rtc_cntl::wakeup_cause;
use esp_hal::system::SleepSource;
use protocol::{Action, Config, Gesture, Pad, BUTTONS, ON_HOLD_MS};
use static_cell::StaticCell;

esp_bootloader_esp_idf::esp_app_desc!();

/// Subscribers: 2 BLE connection slots + USB + ESP-NOW.
pub static ACTIONS: PubSubChannel<Raw, Action, 8, 4, 1> = PubSubChannel::new();
/// USB configured by a host: route everything over USB, skip BLE (avoids double volume steps).
pub static USB_ON: AtomicBool = AtomicBool::new(false);
pub static BATTERY: AtomicU8 = AtomicU8::new(100);
static CONFIG: BlockingMutex<Raw, Cell<Config>> = BlockingMutex::new(Cell::new(Config::DEFAULT));

pub fn config() -> Config {
    CONFIG.lock(|c| c.get())
}
pub fn set_config(c: Config) {
    CONFIG.lock(|x| x.set(c))
}

/// The tap that woke the cube from deep sleep, so that press isn't lost while links come up.
static WAKE_ACTION: BlockingMutex<Raw, Cell<Option<(Action, Instant)>>> = BlockingMutex::new(Cell::new(None));

/// First link to come up sends it. Dropped after 5 s: a late play/pause would surprise.
pub fn take_wake_action() -> Option<Action> {
    WAKE_ACTION
        .lock(|c| c.take())
        .filter(|(_, at)| at.elapsed() < Duration::from_secs(5))
        .map(|(a, _)| a)
}

#[esp_rtos::main]
async fn main(spawner: Spawner) -> ! {
    let p = esp_hal::init(esp_hal::Config::default().with_cpu_clock(CpuClock::max()));
    esp_alloc::heap_allocator!(size: 72 * 1024);
    let timg0 = TimerGroup::new(p.TIMG0);
    esp_rtos::start(timg0.timer0); // Xtensa: no software interrupt argument

    store::init(p.FLASH).await;
    let mut buf = [0u8; 64];
    if let Some(c) = store::load(store::KEY_CONFIG, &mut buf).await.and_then(Config::from_bytes) {
        set_config(c);
    }
    let bond = store::load(store::KEY_BOND, &mut buf).await.and_then(ble::bond_from_bytes);

    // Battery: 2x220k divider on D8 (GPIO7).
    let mut adc_cfg = AdcConfig::new();
    let mut bat_pin = adc_cfg.enable_pin(p.GPIO7, Attenuation::_11dB);
    let mut adc = Adc::new(p.ADC1, adc_cfg);
    read_battery(&mut adc, &mut bat_pin);

    // XIAO user LED, active low.
    let mut led = Output::new(p.GPIO21, Level::High, OutputConfig::default());
    // Order must match protocol::Button: Center, Up, Down, Left, Right = D0..D4.
    let (mut g1, mut g2, mut g3, mut g4, mut g5) = (p.GPIO1, p.GPIO2, p.GPIO3, p.GPIO4, p.GPIO5);
    let mut rtc = Rtc::new(p.LPWR);
    let pull = InputConfig::default().with_pull(Pull::Up);
    let woke_by_button = matches!(wakeup_cause(), SleepSource::Ext1);

    // Turned off with a 3 s center hold: stay off unless the center key is held ~1 s now.
    let mut flag = [0u8; 4];
    if store::load(store::KEY_OFF, &mut flag).await == Some(&[1][..]) {
        let held = {
            let center = Input::new(g1.reborrow(), pull);
            let t0 = Instant::now();
            while center.is_low() && t0.elapsed() < Duration::from_millis(ON_HOLD_MS as u64) {
                Timer::after_millis(10).await;
            }
            center.is_low()
        };
        if !held {
            g1.rtcio_pullup(true);
            let mut wake: [&mut dyn RtcPin; 1] = [&mut g1];
            let ext1 = Ext1WakeupSource::new(&mut wake, WakeupLevel::Low);
            rtc.sleep_deep(&[&ext1]);
        }
        store::save(store::KEY_OFF, &[0]).await;
        esp_println::println!("power on");
        blink(&mut led, 2, 120).await;
    } else if woke_by_button {
        // Woken from idle sleep: send the key that woke us once a link is up.
        // RTC GPIO n = GPIO n on the S3; buttons are GPIO1..5 in Button order.
        let bits = LPWR::regs().ext_wakeup1_status().read().ext_wakeup1_status().bits();
        if let Some(i) = (0..BUTTONS).find(|i| bits & (1 << (i + 1)) != 0) {
            let a = config().map[i][Gesture::Tap as usize];
            if !matches!(a, Action::None | Action::Battery | Action::CubeOff) {
                WAKE_ACTION.lock(|c| c.set(Some((a, Instant::now()))));
            }
        }
    }

    // The Wokwi simulator has no BLE/Wi-Fi radio or USB OTG: test buttons, config and sleep only.
    #[cfg(not(feature = "wokwi"))]
    {
        static RADIO: StaticCell<esp_radio::Controller<'static>> = StaticCell::new();
        let radio = RADIO.init(esp_radio::init().expect("radio init"));
        let peer = store::load(store::KEY_PEER, &mut buf).await.and_then(|d| d.try_into().ok());
        spawner.must_spawn(usb::run(p.USB0, p.GPIO20, p.GPIO19));
        spawner.must_spawn(ble::run(radio, p.BT, bond));
        spawner.must_spawn(espnow::run(radio, p.WIFI, peer));
    }
    #[cfg(feature = "wokwi")]
    let _ = (spawner, bond);
    esp_println::println!("playcube ready");

    let mut off = false;
    {
        let pins = [
            Input::new(g1.reborrow(), pull),
            Input::new(g2.reborrow(), pull),
            Input::new(g3.reborrow(), pull),
            Input::new(g4.reborrow(), pull),
            Input::new(g5.reborrow(), pull),
        ];
        let mut pad = Pad::new();
        let mut ticker = Ticker::every(Duration::from_millis(10));
        let mut last_active = Instant::now();
        let mut last_bat = Instant::now();
        let publisher = ACTIONS.immediate_publisher();
        // Don't let the waking (or power-on) press's release count as a new tap.
        while pins.iter().any(|p| p.is_low()) {
            Timer::after_millis(10).await;
        }

        'run: loop {
            ticker.next().await;
            let cfg = config();
            let pressed: [bool; BUTTONS] = core::array::from_fn(|i| pins[i].is_low());
            let mut fired = [Action::None; 8];
            let mut n = 0;
            pad.poll(Instant::now().as_millis() as u32, pressed, &cfg, |a| {
                if n < fired.len() {
                    fired[n] = a;
                    n += 1;
                }
            });
            if pad.any_pressed() {
                last_active = Instant::now();
            }
            for &a in &fired[..n] {
                esp_println::println!("action {:?}", a); // UART log; Wokwi tests read it
                match a {
                    Action::None => {}
                    Action::CubeOff => {
                        off = true;
                        break 'run;
                    }
                    Action::Battery => {
                        read_battery(&mut adc, &mut bat_pin);
                        blink(&mut led, BATTERY.load(Ordering::Relaxed) / 25 + 1, 200).await;
                    }
                    _ => publisher.publish_immediate(a),
                }
            }
            if last_bat.elapsed() > Duration::from_secs(60) {
                read_battery(&mut adc, &mut bat_pin);
                last_bat = Instant::now();
            }
            let idle = Duration::from_secs(cfg.idle_secs as u64);
            if cfg.idle_secs > 0 && !USB_ON.load(Ordering::Relaxed) && last_active.elapsed() >= idle {
                break 'run;
            }
        }

        esp_println::println!("{}", if off { "power off" } else { "sleeping" });
        if off {
            blink(&mut led, 3, 80).await;
        }
        // Sleeping while a button is still down would wake us straight away.
        while pins.iter().any(|p| p.is_low()) {
            Timer::after_millis(10).await;
        }
        Timer::after_millis(50).await;
    } // inputs dropped; pins free for RTC wake config

    // shortcut: internal RTC pull-ups may not hold in deep sleep on every board; wiring.md adds 100k externals.
    g1.rtcio_pullup(true);
    if off {
        // Off: only the center key can wake it, and must then be held (checked at boot).
        store::save(store::KEY_OFF, &[1]).await;
        let mut wake: [&mut dyn RtcPin; 1] = [&mut g1];
        let ext1 = Ext1WakeupSource::new(&mut wake, WakeupLevel::Low);
        rtc.sleep_deep(&[&ext1]);
    }
    g2.rtcio_pullup(true);
    g3.rtcio_pullup(true);
    g4.rtcio_pullup(true);
    g5.rtcio_pullup(true);
    let mut wake: [&mut dyn RtcPin; 5] = [&mut g1, &mut g2, &mut g3, &mut g4, &mut g5];
    let ext1 = Ext1WakeupSource::new(&mut wake, WakeupLevel::Low); // ESP32-S3: any pin low wakes
    rtc.sleep_deep(&[&ext1]);
}

fn read_battery(adc: &mut Adc<'static, ADC1<'static>, Blocking>, pin: &mut AdcPin<GPIO7<'static>, ADC1<'static>>) {
    let raw = nb::block!(adc.read_oneshot(pin)).unwrap_or(0) as u32;
    // 11 dB ≈ 0..3100 mV full scale, divider halves the cell voltage.
    let mv = raw * 3100 / 4095 * 2;
    let pct = mv.saturating_sub(3300) * 100 / (4200 - 3300);
    BATTERY.store(pct.min(100) as u8, Ordering::Relaxed);
}

async fn blink(led: &mut Output<'_>, times: u8, ms: u64) {
    for _ in 0..times {
        led.set_low();
        Timer::after_millis(ms).await;
        led.set_high();
        Timer::after_millis(ms).await;
    }
}
