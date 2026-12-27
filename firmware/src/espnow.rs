//! Link to the PlayCube USB dongle over ESP-NOW, for PCs without Bluetooth.
//! No connection to set up: a press goes out in a few ms, even straight after waking.
//!
//! Pairing: plug in a dongle (it offers for 60 s), then wake the cube. For its first
//! 5 s awake the cube also listens for offers and pairs with (or switches to) the dongle
//! it hears. Presses keep flowing to the current dongle meanwhile.
use core::cell::Cell;
use core::sync::atomic::Ordering;

use embassy_futures::join::join;
use embassy_futures::select::{select, Either};
use embassy_sync::blocking_mutex::raw::NoopRawMutex;
use embassy_sync::mutex::Mutex;
use embassy_time::{Duration, Instant, Timer};
use esp_hal::peripherals::WIFI;
use esp_radio::esp_now::{EspNowManager, EspNowSender, EspNowWifiInterface, PeerInfo};
use esp_radio::wifi::{PowerSaveMode, WifiMode};
use protocol::{Action, NOW_ACTION, NOW_BATTERY, NOW_MAGIC, NOW_OFFER, NOW_PAIR_ACK, NOW_PAIR_REQ};

use crate::{config, store, take_wake_action, ACTIONS, BATTERY, USB_ON};

const LISTEN_FOR_OFFERS: Duration = Duration::from_secs(5);

#[embassy_executor::task]
pub async fn run(radio: &'static esp_radio::Controller<'static>, wifi: WIFI<'static>, peer: Option<[u8; 6]>) {
    let Ok((mut ctrl, ifaces)) = esp_radio::wifi::new(radio, wifi, Default::default()) else { return };
    if ctrl.set_mode(WifiMode::Sta).is_err() || ctrl.start_async().await.is_err() {
        return;
    }
    // Modem sleep between frames: sending still works and costs far less than full RX.
    let _ = ctrl.set_power_saving(PowerSaveMode::Minimum);
    let _ = ifaces.esp_now.set_channel(1); // dongle uses the same fixed channel
    let (mgr, tx, mut rx) = ifaces.esp_now.split();
    let tx = Mutex::<NoopRawMutex, _>::new(tx);
    let dongle = Cell::new(peer);
    if let Some(d) = peer {
        add_peer(&mgr, d);
    }
    // Subscribe before anything else so no press is lost while we listen.
    let Ok(mut sub) = ACTIONS.subscriber() else { return };

    let listen = async {
        let deadline = Instant::now() + LISTEN_FOR_OFFERS;
        loop {
            let Either::First(r) = select(rx.receive_async(), Timer::at(deadline)).await else { break };
            let from = r.info.src_address;
            if r.data() == [NOW_MAGIC, NOW_OFFER] {
                add_peer(&mgr, from);
                let _ = tx.lock().await.send_async(&from, &[NOW_MAGIC, NOW_PAIR_REQ]).await;
            } else if r.data() == [NOW_MAGIC, NOW_PAIR_ACK] && dongle.get() != Some(from) {
                store::save(store::KEY_PEER, &from).await;
                dongle.set(Some(from));
            }
        }
    };
    let presses = async {
        if let (Some(d), false) = (dongle.get(), USB_ON.load(Ordering::Relaxed)) {
            if let Some(a) = take_wake_action() {
                send(&tx, &d, a).await;
            }
        }
        let mut battery_due = true; // report once right after waking, then every 30 s
        loop {
            if battery_due {
                if let (Some(d), false) = (dongle.get(), USB_ON.load(Ordering::Relaxed)) {
                    let frame = [NOW_MAGIC, NOW_BATTERY, BATTERY.load(Ordering::Relaxed)];
                    let _ = tx.lock().await.send_async(&d, &frame).await;
                }
            }
            match select(sub.next_message_pure(), Timer::after_secs(30)).await {
                Either::First(a) => {
                    battery_due = false;
                    if let (Some(d), false) = (dongle.get(), USB_ON.load(Ordering::Relaxed)) {
                        send(&tx, &d, a).await;
                    }
                }
                Either::Second(()) => battery_due = true,
            }
        }
    };
    let listen_then_maybe_stop = async {
        listen.await;
        if dongle.get().is_none() {
            // No dongle to talk to: switch Wi-Fi off to save battery. BLE keeps running.
            let _ = ctrl.stop_async().await;
        }
    };
    join(listen_then_maybe_stop, presses).await;
}

async fn send(tx: &Mutex<NoopRawMutex, EspNowSender<'_>>, dongle: &[u8; 6], a: Action) {
    // Media keys and host actions only; local actions never leave the cube.
    if a.consumer_usage().is_none() && a.system_bit().is_none() && !a.needs_host() {
        return;
    }
    let frame = [NOW_MAGIC, NOW_ACTION, a as u8, config().seek_secs];
    let mut tx = tx.lock().await;
    // One retry: ESP-NOW acks at the MAC layer, so a failure means the dongle missed it.
    for _ in 0..2 {
        if tx.send_async(dongle, &frame).await.is_ok() {
            return;
        }
    }
}

fn add_peer(mgr: &EspNowManager<'_>, addr: [u8; 6]) {
    if !mgr.peer_exists(&addr) {
        let _ = mgr.add_peer(PeerInfo {
            interface: EspNowWifiInterface::Sta,
            peer_address: addr,
            lmk: None,
            channel: None,
            encrypt: false,
        });
    }
}
