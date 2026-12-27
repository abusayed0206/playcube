<p align="center"><img src="config-app/icon.svg" width="96" height="96" alt="PlayCube logo"></p>

<h1 align="center">PlayCube</h1>
<p align="center"><a href="https://playcube.sayed.app">playcube.sayed.app</a></p>

A 5-button wireless media controller cube for your PC: play/pause, volume, next/previous, seek, and PC sleep, lock and shutdown.

- **No software needed** for media and volume keys and PC sleep. The cube pairs as a Bluetooth keyboard (BLE HID).
- **PC without Bluetooth?** Plug the USB-C cable in and the cube works as a wired USB keyboard. The cable also charges it.
- **Host app** (Windows tray app, optional) adds seek ±N s, lock, shutdown, restart and hibernate.
- **Phone setup page** (optional) lets you remap every button. It's a Web Bluetooth page, so open it in Chrome on Android.

```
protocol/    shared Rust crate: actions, config bytes, button gesture logic (+ tests)
firmware/    ESP32-S3 firmware (esp-hal, embassy, trouble-host BLE, embassy-usb)
host/        Windows tray app (btleplug, serialport, Windows media session API)
config-app/  phone setup page (one HTML file)
hardware/    BOM, wiring, enclosure notes
```

## Hardware
- Seeed XIAO ESP32-S3, a 603040 LiPo, 5 Kailh Choc v1 switches and a 6×6×5 mm tactile switch. Full list: [hardware/BOM.md](hardware/BOM.md), wiring: [hardware/wiring.md](hardware/wiring.md).
- Enclosure: a 60 × 60 × 40 mm printed PETG cube with a round D-pad of printed keycaps, a flexing power tab in the right wall, and a screw-on lid that holds the XIAO and the battery. See [hardware/enclosure.md](hardware/enclosure.md).

## Default buttons
| Button | Tap | Double | Hold |
|---|---|---|---|
| Center | Play/Pause | Mute | Lock PC* |
| Up / Down | Volume + / − | – | Volume, repeating |
| Left / Right | Previous / Next | – | Seek −/+10 s* repeating |
| Power (side) | Blink battery level (1–5 blinks) | PC sleep | 3 s: cube off |
| Power + Center, 2 s | Shut down PC* (10 s, Cancel dialog) | | |

\* needs the host app running. Any button wakes the cube. It turns itself off after 10 idle minutes, except when it's on USB.

## Build (GitHub Actions only)
Push to GitHub and the workflows produce:
- `firmware.yml` → the `playcube-firmware` ELF
- `host.yml` → runs the tests, then builds `playcube-host.exe`
- `pages.yml` → publishes `config-app/` to https://playcube.sayed.app

## First use
1. Flash: hold BOOT, plug in, then run `espflash flash --chip esp32s3 playcube-firmware`.
2. In Windows Settings → Bluetooth → Add device, pick **PlayCube**. After that it reconnects on its own.
3. Optional: run `playcube-host.exe` and tick "Start with Windows" in the tray menu.
4. Optional: on your phone, open https://playcube.sayed.app in Chrome, then Connect → change buttons → Save.

## Status
Early prototype. The firmware and host app are written but not yet tested on hardware, and the CI builds are the first compile check.

## Known limits
- One bonded PC at a time. Pairing a new PC replaces the old bond.
- The phone page doesn't work on iOS, because Safari has no Web Bluetooth.
- In wired mode, config changes still go over BLE.
- Linux/macOS host backends and the ESP-NOW USB dongle are not built yet.

## License
MIT. See [LICENSE](LICENSE).
