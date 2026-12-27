//! BLE HID-over-GATT (media + system keys) plus the custom event/config service.
//! Two connection slots: the PC, and optionally the phone config app or host app.
use core::sync::atomic::Ordering;

use bt_hci::controller::ExternalController;
use embassy_futures::select::select;
use embassy_sync::blocking_mutex::raw::NoopRawMutex;
use embassy_sync::mutex::Mutex;
use embassy_time::Timer;
use esp_hal::peripherals::BT;
use esp_radio::ble::controller::BleConnector;
use protocol::{Action, Config, CONFIG_LEN, HID_REPORT_DESC};
use trouble_host::prelude::*;

use crate::{config, set_config, store, take_wake_action, ACTIONS, BATTERY, USB_ON};

const CONNS: usize = 2;
const L2CAP_CHANNELS: usize = 4; // signal + att per connection


/// protocol::SERVICE_UUID in little-endian, for the scan response (host app filters on it).
const SERVICE_UUID_LE: [u8; 16] =
    [0x10, 0x0b, 0x2f, 0x1c, 0x5a, 0x3d, 0x7e, 0x9b, 0x1a, 0x4c, 0x2f, 0x8b, 0x01, 0x00, 0x3c, 0x6e];

#[gatt_server]
struct Server {
    hid: HidService,
    battery: BatteryService,
    cube: CubeService,
}

#[gatt_service(uuid = service::HUMAN_INTERFACE_DEVICE)]
struct HidService {
    #[characteristic(uuid = "2a4a", read, value = [0x11, 0x01, 0x00, 0x03])]
    hid_info: [u8; 4],
    #[characteristic(uuid = "2a4b", read, value = HID_REPORT_DESC)]
    report_map: [u8; 52],
    #[characteristic(uuid = "2a4c", write_without_response)]
    control_point: u8,
    #[characteristic(uuid = "2a4e", read, write_without_response, value = 1)]
    protocol_mode: u8,
    #[descriptor(uuid = "2908", read, value = [1u8, 1u8])]
    #[characteristic(uuid = "2a4d", read, notify)]
    consumer: [u8; 2],
    #[descriptor(uuid = "2908", read, value = [2u8, 1u8])]
    #[characteristic(uuid = "2a4d", read, notify)]
    system: [u8; 1],
}

#[gatt_service(uuid = service::BATTERY)]
struct BatteryService {
    #[characteristic(uuid = characteristic::BATTERY_LEVEL, read, notify, value = 100)]
    level: u8,
}

// UUIDs must match protocol::{SERVICE,EVENT,CONFIG}_UUID.
#[gatt_service(uuid = "6e3c0001-8b2f-4c1a-9b7e-3d5a1c2f0b10")]
struct CubeService {
    /// [action, seek_secs] for actions that need the host app.
    #[characteristic(uuid = "6e3c0002-8b2f-4c1a-9b7e-3d5a1c2f0b10", read, notify)]
    event: [u8; 2],
    /// protocol::Config bytes.
    #[characteristic(uuid = "6e3c0003-8b2f-4c1a-9b7e-3d5a1c2f0b10", read, write)]
    config: [u8; CONFIG_LEN],
}

/// The hardware RNG is a true RNG while the radio is on, which is always the case here.
struct HwRng(esp_hal::rng::Rng);
impl rand_core::RngCore for HwRng {
    fn next_u32(&mut self) -> u32 {
        self.0.random()
    }
    fn next_u64(&mut self) -> u64 {
        (self.0.random() as u64) << 32 | self.0.random() as u64
    }
    fn fill_bytes(&mut self, dest: &mut [u8]) {
        self.0.read(dest)
    }
    fn try_fill_bytes(&mut self, dest: &mut [u8]) -> Result<(), rand_core::Error> {
        self.0.read(dest);
        Ok(())
    }
}
impl rand_core::CryptoRng for HwRng {}

#[embassy_executor::task]
pub async fn run(radio: &'static esp_radio::Controller<'static>, bt: BT<'static>, bond: Option<BondInformation>) {
    let connector = BleConnector::new(radio, bt, Default::default()).expect("ble connector");
    let controller: ExternalController<_, 20> = ExternalController::new(connector);

    // Static random address derived from the chip MAC: stable across reboots, so bonds stay valid.
    let mac = esp_hal::efuse::Efuse::mac_address();
    let address = Address::random([mac[5], mac[4], mac[3], mac[2], mac[1], mac[0] | 0xC0]);

    let mut rng = HwRng(esp_hal::rng::Rng::new());
    let mut resources: HostResources<DefaultPacketPool, CONNS, L2CAP_CHANNELS> = HostResources::new();
    let stack = trouble_host::new(controller, &mut resources)
        .set_random_address(address)
        .set_random_generator_seed(&mut rng);
    if let Some(b) = bond {
        let _ = stack.add_bond_information(b);
    }
    let Host { peripheral, mut runner, .. } = stack.build();

    let server = Server::new_with_config(GapConfig::Peripheral(PeripheralConfig {
        name: "PlayCube",
        appearance: &appearance::human_interface_device::KEYBOARD,
    }))
    .expect("gatt server");
    let _ = server.set(&server.cube.config, &config().to_bytes());

    let peripheral = Mutex::<NoopRawMutex, _>::new(peripheral);
    select(runner.run(), embassy_futures::join::join(slot(&peripheral, &server), slot(&peripheral, &server))).await;
}

/// One connection slot: advertise (one slot at a time) -> serve until disconnect -> repeat.
async fn slot<'v, C: Controller>(peripheral: &Mutex<NoopRawMutex, Peripheral<'v, C, DefaultPacketPool>>, server: &Server<'v>) {
    loop {
        let conn = {
            let mut p = peripheral.lock().await;
            match advertise(&mut p, server).await {
                Ok(c) => c,
                Err(_) => {
                    drop(p);
                    Timer::after_secs(1).await;
                    continue;
                }
            }
        };
        serve(server, &conn).await;
    }
}

async fn advertise<'v, 's, C: Controller>(
    p: &mut Peripheral<'v, C, DefaultPacketPool>,
    server: &'s Server<'v>,
) -> Result<GattConnection<'v, 's, DefaultPacketPool>, BleHostError<C::Error>> {
    let mut adv = [0u8; 31];
    let adv_len = AdStructure::encode_slice(
        &[
            AdStructure::Flags(LE_GENERAL_DISCOVERABLE | BR_EDR_NOT_SUPPORTED),
            AdStructure::ServiceUuids16(&[[0x12, 0x18]]), // HID 0x1812
            AdStructure::Unknown { ty: 0x19, data: &[0xC1, 0x03] }, // appearance: keyboard
            AdStructure::CompleteLocalName(b"PlayCube"),
        ],
        &mut adv,
    )?;
    let mut scan = [0u8; 31];
    let scan_len = AdStructure::encode_slice(&[AdStructure::ServiceUuids128(&[SERVICE_UUID_LE])], &mut scan)?;
    // Fast advertising (20-30 ms) so a bonded PC reconnects within a few hundred ms of wake.
    // The cube only advertises while awake, and deep-sleeps when idle, so the cost is small.
    let params = AdvertisementParameters {
        interval_min: embassy_time::Duration::from_millis(20),
        interval_max: embassy_time::Duration::from_millis(30),
        ..Default::default()
    };
    let advertiser = p
        .advertise(
            &params,
            Advertisement::ConnectableScannableUndirected { adv_data: &adv[..adv_len], scan_data: &scan[..scan_len] },
        )
        .await?;
    let conn = advertiser.accept().await?.with_attribute_server(server)?;
    let _ = conn.raw().set_bondable(true);
    Ok(conn)
}

async fn serve<P: PacketPool>(server: &Server<'_>, conn: &GattConnection<'_, '_, P>) {
    let _ = server.set(&server.battery.level, &BATTERY.load(Ordering::Relaxed));
    let Ok(mut sub) = ACTIONS.subscriber() else { return };

    let events = async {
        loop {
            match conn.next().await {
                GattConnectionEvent::Disconnected { .. } => break,
                GattConnectionEvent::PairingComplete { bond: Some(bond), .. } => {
                    store::save(store::KEY_BOND, &bond_to_bytes(&bond)).await;
                }
                GattConnectionEvent::Gatt { event } => {
                    let is_cfg = matches!(&event, GattEvent::Write(w) if w.handle() == server.cube.config.handle);
                    if let Ok(reply) = event.accept() {
                        reply.send().await;
                    }
                    if is_cfg {
                        on_config_write(server).await;
                    }
                }
                _ => {}
            }
        }
    };
    // Windows shows this % in Bluetooth settings; notify when it changes so it stays current.
    let battery = async {
        let mut last = BATTERY.load(Ordering::Relaxed);
        loop {
            Timer::after_secs(60).await;
            let now = BATTERY.load(Ordering::Relaxed);
            if now != last {
                last = now;
                let _ = server.battery.level.notify(conn, &now).await;
            }
        }
    };
    let sends = async {
        // Replay the press that woke the cube, once the link has had time to encrypt.
        Timer::after_millis(400).await;
        if !USB_ON.load(Ordering::Relaxed) {
            if let Some(a) = take_wake_action() {
                send(server, conn, a).await;
            }
        }
        loop {
            let a = sub.next_message_pure().await;
            if !USB_ON.load(Ordering::Relaxed) {
                send(server, conn, a).await;
            }
        }
    };
    select(events, select(sends, battery)).await;
}

async fn on_config_write(server: &Server<'_>) {
    let parsed = server.get(&server.cube.config).ok().and_then(|b| Config::from_bytes(&b));
    match parsed {
        Some(c) => {
            set_config(c);
            store::save(store::KEY_CONFIG, &c.to_bytes()).await;
        }
        // Invalid bytes from the client: put the current config back so reads stay truthful.
        None => {
            let _ = server.set(&server.cube.config, &config().to_bytes());
        }
    }
}

async fn send<P: PacketPool>(server: &Server<'_>, conn: &GattConnection<'_, '_, P>, a: Action) {
    if let Some(u) = a.consumer_usage() {
        let _ = server.hid.consumer.notify(conn, &u.to_le_bytes()).await;
        Timer::after_millis(15).await;
        let _ = server.hid.consumer.notify(conn, &[0, 0]).await;
    } else if let Some(bit) = a.system_bit() {
        let _ = server.hid.system.notify(conn, &[bit]).await;
        Timer::after_millis(15).await;
        let _ = server.hid.system.notify(conn, &[0]).await;
    } else if a.needs_host() {
        let _ = server.cube.event.notify(conn, &[a as u8, config().seek_secs]).await;
    }
}

// shortcut: one bond only (the last PC paired). Store a small list if you switch between PCs.
// Layout: addr[6] ltk[16] has_irk[1] irk[16] level[1].
fn bond_to_bytes(b: &BondInformation) -> [u8; 40] {
    let mut out = [0u8; 40];
    out[0..6].copy_from_slice(b.identity.bd_addr.raw());
    out[6..22].copy_from_slice(&b.ltk.0.to_le_bytes());
    if let Some(irk) = &b.identity.irk {
        out[22] = 1;
        out[23..39].copy_from_slice(&irk.0.to_le_bytes());
    }
    out[39] = match b.security_level {
        SecurityLevel::NoEncryption => 0,
        SecurityLevel::Encrypted => 1,
        SecurityLevel::EncryptedAuthenticated => 2,
    };
    out
}

pub fn bond_from_bytes(d: &[u8]) -> Option<BondInformation> {
    if d.len() != 40 {
        return None;
    }
    let mut addr = [0u8; 6];
    addr.copy_from_slice(&d[0..6]);
    let u128_at = |i: usize| u128::from_le_bytes(d[i..i + 16].try_into().unwrap());
    Some(BondInformation {
        identity: Identity {
            bd_addr: BdAddr::new(addr),
            irk: (d[22] == 1).then(|| IdentityResolvingKey(u128_at(23))),
        },
        ltk: LongTermKey(u128_at(6)),
        security_level: match d[39] {
            2 => SecurityLevel::EncryptedAuthenticated,
            1 => SecurityLevel::Encrypted,
            _ => SecurityLevel::NoEncryption,
        },
        is_bonded: true,
    })
}
