//! Wired mode for PCs without Bluetooth: USB HID (same report map as BLE) + CDC serial for host events.
//! Note: this takes over the XIAO's USB port, so to reflash hold BOOT while plugging in.
use core::sync::atomic::Ordering;

use embassy_futures::join::join;
use embassy_time::{with_timeout, Duration, Timer};
use embassy_usb::class::cdc_acm::{CdcAcmClass, State as CdcState};
use embassy_usb::class::hid::{Config as HidConfig, HidWriter, State as HidState};
use embassy_usb::{Builder, Config as UsbConfig, Handler};
use esp_hal::otg_fs::asynch::{Config as DriverConfig, Driver};
use esp_hal::otg_fs::Usb;
use esp_hal::peripherals::{GPIO19, GPIO20, USB0};
use embassy_futures::select::{select, Either};
use protocol::{SERIAL_BATTERY, SERIAL_MAGIC, USB_PID, USB_VID};
use static_cell::StaticCell;

use crate::{config, ACTIONS, BATTERY, USB_ON};

struct Flag {
    configured: bool,
}
impl Flag {
    fn set(&mut self, configured: bool) {
        self.configured = configured;
        USB_ON.store(configured, Ordering::Relaxed);
    }
}
impl Handler for Flag {
    fn enabled(&mut self, on: bool) {
        if !on {
            self.set(false);
        }
    }
    fn reset(&mut self) {
        self.set(false);
    }
    fn configured(&mut self, on: bool) {
        self.set(on);
    }
    // Unplugged (no SOFs) or PC asleep: fall back to BLE; resume restores the configured state.
    fn suspended(&mut self, suspended: bool) {
        USB_ON.store(!suspended && self.configured, Ordering::Relaxed);
    }
}

#[embassy_executor::task]
pub async fn run(usb0: USB0<'static>, dp: GPIO20<'static>, dm: GPIO19<'static>) {
    static EP_MEM: StaticCell<[u8; 1024]> = StaticCell::new();
    static CONFIG_DESC: StaticCell<[u8; 256]> = StaticCell::new();
    static BOS_DESC: StaticCell<[u8; 256]> = StaticCell::new();
    static CONTROL: StaticCell<[u8; 64]> = StaticCell::new();
    static HID: StaticCell<HidState> = StaticCell::new();
    static CDC: StaticCell<CdcState> = StaticCell::new();
    static FLAG: StaticCell<Flag> = StaticCell::new();

    let driver = Driver::new(Usb::new(usb0, dp, dm), EP_MEM.init([0; 1024]), DriverConfig::default());
    let mut cfg = UsbConfig::new(USB_VID, USB_PID);
    cfg.manufacturer = Some("DIY");
    cfg.product = Some("PlayCube");
    cfg.serial_number = Some("1");

    let mut builder = Builder::new(
        driver,
        cfg,
        CONFIG_DESC.init([0; 256]),
        BOS_DESC.init([0; 256]),
        &mut [],
        CONTROL.init([0; 64]),
    );
    let mut hid = HidWriter::<_, 8>::new(
        &mut builder,
        HID.init(HidState::new()),
        HidConfig { report_descriptor: &protocol::HID_REPORT_DESC, request_handler: None, poll_ms: 10, max_packet_size: 8 },
    );
    let mut cdc = CdcAcmClass::new(&mut builder, CDC.init(CdcState::new()), 64);
    builder.handler(FLAG.init(Flag { configured: false }));
    let mut dev = builder.build();

    let Ok(mut sub) = ACTIONS.subscriber() else { return };
    let work = async {
        loop {
            // Every 30 s, tell the host app the battery level (it shows it in the tray).
            let a = match select(sub.next_message_pure(), Timer::after_secs(30)).await {
                Either::First(a) => a,
                Either::Second(()) => {
                    if USB_ON.load(Ordering::Relaxed) {
                        let frame = [SERIAL_MAGIC, SERIAL_BATTERY, BATTERY.load(Ordering::Relaxed)];
                        let _ = with_timeout(Duration::from_millis(50), cdc.write_packet(&frame)).await;
                    }
                    continue;
                }
            };
            if !USB_ON.load(Ordering::Relaxed) {
                continue;
            }
            if let Some(u) = a.consumer_usage() {
                let [lo, hi] = u.to_le_bytes();
                let _ = hid.write(&[1, lo, hi]).await;
                Timer::after_millis(15).await;
                let _ = hid.write(&[1, 0, 0]).await;
            } else if let Some(bit) = a.system_bit() {
                let _ = hid.write(&[2, bit]).await;
                Timer::after_millis(15).await;
                let _ = hid.write(&[2, 0]).await;
            } else if a.needs_host() {
                // Timeout: with no host app reading the port, never stall the HID keys behind it.
                let frame = [SERIAL_MAGIC, a as u8, config().seek_secs];
                let _ = with_timeout(Duration::from_millis(50), cdc.write_packet(&frame)).await;
            }
        }
    };
    join(dev.run(), work).await;
}
