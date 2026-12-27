//! Receives host-only actions from the cube over BLE (btleplug) or USB serial (wired/dongle).
use std::sync::mpsc::Sender;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use btleplug::api::{Central, Manager as _, Peripheral as _, ScanFilter};
use btleplug::platform::{Manager, Peripheral};
use futures::StreamExt;
use protocol::{Action, EVENT_UUID, SERIAL_BATTERY, SERIAL_MAGIC, SERVICE_UUID, USB_PID, USB_VID};
use serialport::SerialPortType;
use uuid::Uuid;

pub type Tx = Sender<(Action, u8)>;

#[derive(Default, Clone)]
pub struct Status {
    pub ble: String,
    pub usb: bool,
    pub battery: Option<u8>,
}
pub type Shared = Arc<Mutex<Status>>;

const BATTERY_LEVEL: Uuid = Uuid::from_u128(0x00002a19_0000_1000_8000_00805f9b34fb);

fn set(st: &Shared, f: impl FnOnce(&mut Status)) {
    f(&mut st.lock().unwrap());
}

pub async fn ble_loop(tx: Tx, st: Shared) {
    let service = Uuid::parse_str(SERVICE_UUID).unwrap();
    loop {
        set(&st, |s| s.ble = "BLE: searching…".into());
        match find(service).await {
            Ok(Some(p)) => {
                if let Err(e) = session(&p, &tx, &st).await {
                    eprintln!("BLE session ended: {e}");
                }
            }
            Ok(None) => {}
            Err(e) => set(&st, |s| s.ble = format!("BLE: {e}")),
        }
        set(&st, |s| s.battery = None);
        tokio::time::sleep(Duration::from_secs(3)).await;
    }
}

async fn find(service: Uuid) -> btleplug::Result<Option<Peripheral>> {
    let manager = Manager::new().await?;
    let Some(adapter) = manager.adapters().await?.into_iter().next() else {
        return Err(btleplug::Error::Other("no Bluetooth adapter".into()));
    };
    adapter.start_scan(ScanFilter { services: vec![service] }).await?;
    tokio::time::sleep(Duration::from_secs(4)).await;
    let _ = adapter.stop_scan().await;
    for p in adapter.peripherals().await? {
        if let Ok(Some(props)) = p.properties().await {
            if props.services.contains(&service) || props.local_name.as_deref() == Some("PlayCube") {
                return Ok(Some(p));
            }
        }
    }
    Ok(None)
}

async fn session(p: &Peripheral, tx: &Tx, st: &Shared) -> btleplug::Result<()> {
    let event = Uuid::parse_str(EVENT_UUID).unwrap();
    if !p.is_connected().await? {
        p.connect().await?;
    }
    p.discover_services().await?;
    let chars = p.characteristics();
    let Some(ev) = chars.iter().find(|c| c.uuid == event) else {
        return Err(btleplug::Error::Other("cube has no event characteristic".into()));
    };
    let battery = chars.iter().find(|c| c.uuid == BATTERY_LEVEL).cloned();
    p.subscribe(ev).await?;
    let mut notes = p.notifications().await?;
    set(st, |s| s.ble = "BLE: connected".into());

    let mut tick = tokio::time::interval(Duration::from_secs(30));
    loop {
        tokio::select! {
            n = notes.next() => match n {
                Some(n) if n.uuid == event => {
                    if let [a, arg] = n.value[..] {
                        if let Some(a) = Action::from_u8(a) {
                            let _ = tx.send((a, arg));
                        }
                    }
                }
                Some(_) => {}
                None => return Ok(()),
            },
            _ = tick.tick() => {
                // Notification streams don't always end on disconnect (WinRT), so poll.
                if !p.is_connected().await.unwrap_or(false) {
                    return Ok(());
                }
                if let Some(b) = &battery {
                    if let Ok(v) = p.read(b).await {
                        set(st, |s| s.battery = v.first().copied());
                    }
                }
            }
        }
    }
}

pub fn serial_loop(tx: Tx, st: Shared) {
    loop {
        let port = serialport::available_ports().ok().and_then(|ps| {
            ps.into_iter().find(|p| matches!(&p.port_type, SerialPortType::UsbPort(u) if u.vid == USB_VID && u.pid == USB_PID))
        });
        let Some(info) = port else {
            set(&st, |s| s.usb = false);
            std::thread::sleep(Duration::from_secs(2));
            continue;
        };
        let Ok(mut port) = serialport::new(&info.port_name, 115_200).timeout(Duration::from_secs(1)).open() else {
            std::thread::sleep(Duration::from_secs(2));
            continue;
        };
        let _ = port.write_data_terminal_ready(true);
        set(&st, |s| s.usb = true);
        let mut pending = Vec::new();
        let mut buf = [0u8; 64];
        loop {
            match port.read(&mut buf) {
                Ok(n) => {
                    pending.extend_from_slice(&buf[..n]);
                    for f in parse_frames(&mut pending) {
                        match f {
                            Frame::Action(a, arg) => {
                                let _ = tx.send((a, arg));
                            }
                            Frame::Battery(pct) => set(&st, |s| s.battery = Some(pct)),
                        }
                    }
                }
                Err(e) if e.kind() == std::io::ErrorKind::TimedOut => {}
                Err(_) => break, // unplugged
            }
        }
        set(&st, |s| s.usb = false);
    }
}

#[derive(Debug, PartialEq)]
enum Frame {
    Action(Action, u8),
    Battery(u8),
}

/// Pulls complete [MAGIC, action|BATTERY, arg] frames out of `buf`, keeping any partial tail.
fn parse_frames(buf: &mut Vec<u8>) -> Vec<Frame> {
    let mut out = Vec::new();
    let mut i = 0;
    while i < buf.len() {
        if buf[i] != SERIAL_MAGIC {
            i += 1;
            continue;
        }
        if i + 3 > buf.len() {
            break;
        }
        let (kind, arg) = (buf[i + 1], buf[i + 2]);
        if kind == SERIAL_BATTERY {
            out.push(Frame::Battery(arg.min(100)));
        } else if let Some(a) = Action::from_u8(kind) {
            out.push(Frame::Action(a, arg));
        }
        i += 3;
    }
    buf.drain(..i);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn frames_with_noise_and_partial_tail() {
        let mut b = vec![0x00, SERIAL_MAGIC, Action::SeekFwd as u8, 10, SERIAL_MAGIC, Action::Lock as u8];
        assert_eq!(parse_frames(&mut b), vec![Frame::Action(Action::SeekFwd, 10)]);
        assert_eq!(b, vec![SERIAL_MAGIC, Action::Lock as u8]);
        b.push(0);
        assert_eq!(parse_frames(&mut b), vec![Frame::Action(Action::Lock, 0)]);
        assert!(b.is_empty());
    }

    #[test]
    fn unknown_actions_are_dropped_and_frames_split_across_reads() {
        let mut b = vec![SERIAL_MAGIC, 250, 0, SERIAL_MAGIC];
        assert!(parse_frames(&mut b).is_empty());
        assert_eq!(b, vec![SERIAL_MAGIC]);
        b.extend([Action::Shutdown as u8, 0]);
        assert_eq!(parse_frames(&mut b), vec![Frame::Action(Action::Shutdown, 0)]);
    }

    #[test]
    fn battery_frames_are_reported_and_clamped() {
        let mut b = vec![SERIAL_MAGIC, SERIAL_BATTERY, 57, SERIAL_MAGIC, SERIAL_BATTERY, 250];
        assert_eq!(parse_frames(&mut b), vec![Frame::Battery(57), Frame::Battery(100)]);
    }

    #[test]
    fn every_host_action_survives_the_wire() {
        for v in 0..=255u8 {
            let Some(a) = Action::from_u8(v) else { continue };
            let mut b = vec![SERIAL_MAGIC, a as u8, 7];
            assert_eq!(parse_frames(&mut b), vec![Frame::Action(a, 7)], "{a:?}");
        }
    }
}
