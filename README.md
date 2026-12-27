<p align="center"><img src="config-app/icon.svg" width="96" height="96" alt="PlayCube logo"></p>

<h1 align="center">PlayCube</h1>
<p align="center"><a href="https://playcube.sayed.app">playcube.sayed.app</a></p>

A 5-button wireless media controller cube for your PC: play/pause, volume, next/previous, seek, and PC sleep, lock and shutdown.

- **No software needed** for media and volume keys and PC sleep. The cube pairs as a Bluetooth keyboard (BLE HID).
- **PC without Bluetooth?** Plug in the tiny PlayCube USB dongle (an ESP32-S3 Super Mini), or use the USB-C cable as a wired keyboard. No Wi-Fi or setup.
- **Host app** (Windows tray app, optional) adds seek ±N s, lock, shutdown, restart and hibernate.
- **Phone setup page** (optional) lets you remap every button. It's a Web Bluetooth page, so open it in Chrome on Android.

```
protocol/    shared Rust crate: actions, config bytes, button gesture logic (+ tests)
firmware/    cube firmware, ESP32-S3 (esp-hal, embassy, trouble-host BLE, embassy-usb, ESP-NOW)
dongle/      USB dongle firmware, ESP32-S3 Super Mini (ESP-NOW -> USB HID + serial)
android/     Android app (Trusted Web Activity around the setup page)
host/        Windows tray app (btleplug, serialport, Windows media session API)
config-app/  phone setup page (one HTML file)
hardware/    BOM, wiring, enclosure notes
```

## Hardware
- Seeed XIAO ESP32-S3, a 502535 LiPo and 5 Kailh Choc v1 switches (no power button: the center key does it); optional ESP32-S3 Super Mini as the USB dongle. **Shopping list with links: [hardware/BUY.md](hardware/BUY.md)**. Parts: [hardware/BOM.md](hardware/BOM.md), wiring: [hardware/wiring.md](hardware/wiring.md).
- Enclosure: a 54 × 54 × 24 mm printed slab with five keys flush with the top (a round play/pause key inside four quarter-segment arrows), a flexing power tab in the left wall and hidden screws. See [hardware/enclosure.md](hardware/enclosure.md).

## How it connects
| PC | Link | Setup | Speed |
|---|---|---|---|
| Has Bluetooth | BLE keyboard (HID) | Pair once in Windows Bluetooth settings | Wakes and reconnects in about 0.5–1.5 s; the press that woke it is sent once connected |
| No Bluetooth | USB dongle, ESP-NOW radio | Plug the dongle in, wake the cube within 60 s: they pair | A few ms, even straight from sleep: no connection to set up |
| Any | USB-C cable | None | Instant; also charges |

The dongle shows up as the same USB keyboard and serial port as the cable, so the host app works with all three. Wi-Fi isn't used: it would drain the battery about 20× faster and need the host app for every key.

## Default buttons
| Key | Tap | Double | Hold |
|---|---|---|---|
| Center | Play/Pause | Mute | 3 s: **off**. While off, hold 1 s: **on** |
| Up / Down | Volume + / − | – | Volume, repeating |
| Left / Right | Previous / Next | – | Seek −/+10 s* repeating |
| Up + Down, 1 s | Battery level: LED blinks 1–5 times | | |
| Left + Right, 2 s | Shut down PC* (10 s, Cancel dialog) | | |

\* needs the host app running. Lock, PC sleep, restart and hibernate can be put on any key in the setup app.

**Sleep and battery:** after 1 minute idle the cube sleeps (about 20 µA). Any key wakes it, and that key is sent once it's reconnected. Expect about 3–6 weeks per charge on the 400 mAh cell, depending on use.

**Battery %** shows in Windows Settings → Bluetooth & devices (next to PlayCube), in the host app's tray icon and menu (over Bluetooth, USB or the dongle), and in the phone app. Up + Down blinks it on the cube.

**Offline:** the cube, dongle, cable and host app never need internet. The phone app caches itself after the first open.

## Build (GitHub Actions only)
Push to GitHub and the workflows produce:
- `firmware.yml` → the `playcube-firmware` (cube) and `playcube-dongle` ELFs
- `sim.yml` → runs the cube firmware in the Wokwi ESP32-S3 simulator and presses its buttons (needs a `WOKWI_CLI_TOKEN` secret)
- `android.yml` → `playcube-android` APK
- `host.yml` → runs the tests, then builds `playcube-host.exe`
- `pages.yml` → publishes `config-app/` to https://playcube.sayed.app

## First use
1. Flash: hold BOOT, plug in, then run `espflash flash --chip esp32s3 playcube-firmware`.
2. In Windows Settings → Bluetooth → Add device, pick **PlayCube**. After that it reconnects on its own.
3. Optional: run `playcube-host.exe` and tick "Start with Windows" in the tray menu.
4. Optional: install the APK (or open https://playcube.sayed.app in Chrome on Android), then Connect → change buttons → Save.
5. No Bluetooth on the PC? Flash the dongle the same way (`playcube-dongle`), plug it in, then wake the cube within 60 s. To pair a different cube later, hold BOOT on the dongle while plugging it in.

## Status
Test and simulation results: [REPORT.md](REPORT.md).

Early prototype. The firmware and host app are written but not yet tested on hardware, and the CI builds are the first compile check.

## Known limits
- One bonded PC at a time. Pairing a new PC replaces the old bond.
- The phone page doesn't work on iOS, because Safari has no Web Bluetooth.
- In wired mode, config changes still go over BLE.
- Linux/macOS host backends are not built yet.
- If one PC has both the dongle and a Bluetooth pairing to the same cube, keys arrive twice: use one per PC.

## License
MIT. See [LICENSE](LICENSE).
