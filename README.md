<p align="center"><img src="config-app/icon.svg" width="88" height="88" alt="PlayCube logo"></p>

<h1 align="center">PlayCube</h1>
<p align="center">An open-source, five-key wireless media controller for your PC.</p>

<p align="center">
  <a href="https://playcube.sayed.app">Website</a> ·
  <a href="https://playcube.sayed.app/connect.html">How it connects</a> ·
  <a href="https://playcube.sayed.app/setup.html">Setup app</a> ·
  <a href="hardware/BUY.md">Shopping list</a> ·
  <a href="REPORT.md">Test report</a> ·
  <a href="https://github.com/abusayed0206/playcube/releases/latest"><b>Downloads</b></a>
</p>

<p align="center">
  <a href="https://github.com/abusayed0206/playcube/actions/workflows/firmware.yml"><img src="https://github.com/abusayed0206/playcube/actions/workflows/firmware.yml/badge.svg" alt="firmware"></a>
  <a href="https://github.com/abusayed0206/playcube/actions/workflows/host.yml"><img src="https://github.com/abusayed0206/playcube/actions/workflows/host.yml/badge.svg" alt="host app"></a>
  <a href="https://github.com/abusayed0206/playcube/actions/workflows/sim.yml"><img src="https://github.com/abusayed0206/playcube/actions/workflows/sim.yml/badge.svg" alt="simulation"></a>
  <a href="https://github.com/abusayed0206/playcube/actions/workflows/android.yml"><img src="https://github.com/abusayed0206/playcube/actions/workflows/android.yml/badge.svg" alt="android"></a>
  <img src="https://img.shields.io/badge/license-MIT-blue" alt="MIT license">
</p>

<p align="center"><img src="config-app/img/cube.gif" width="520" alt="PlayCube turning slowly: a silver rounded slab with four light-gray arrow keys around a round orange play/pause key, all flush with the top"></p>

A 54 mm slab with five flush keys: play/pause, volume, next/previous, seek, and PC sleep, lock or shutdown.

- **No software needed.** It pairs as a Bluetooth keyboard, so media and volume keys just work on Windows.
- **Never loses a press.** It sleeps after a minute idle. The key that wakes it is sent once it reconnects.
- **Weeks per charge.** About 3–6 weeks on 400 mAh. The battery % shows in Windows, the tray app and the phone app.
- **PC without Bluetooth?** Plug in the tiny PlayCube USB dongle (ESP-NOW, a few ms, no Wi-Fi), or use the USB-C cable.
- **Optional apps.** The Windows tray app adds seek, lock, shutdown, restart and hibernate. The Android/web setup app remaps every key.

<table>
  <tr>
    <td width="50%"><img src="config-app/img/top.png" alt="PlayCube from above: round play/pause key with engraved icon inside four arrow keys with chevrons"></td>
    <td width="50%"><img src="config-app/img/section.png" alt="Cutaway: keycaps, low-profile switches in a deck, and the XIAO board below"></td>
  </tr>
  <tr><td align="center">Top: flush keys, engraved icons</td><td align="center">Cutaway: keys, Choc switches on a deck, XIAO ESP32-S3</td></tr>
</table>

## What's in the repo
```
protocol/    shared Rust crate: actions, config bytes, button gesture logic (+ tests)
firmware/    cube firmware, ESP32-S3 (esp-hal, embassy, trouble-host BLE, embassy-usb, ESP-NOW)
dongle/      USB dongle firmware, ESP32-S3 Super Mini (ESP-NOW -> USB HID + serial)
android/     Android app (Trusted Web Activity around the setup page)
host/        Windows tray app (btleplug, serialport, Windows media session API)
config-app/  website: home, connect guide, setup app (playcube.sayed.app)
hardware/    BOM, wiring, shopping list, cube enclosure and dongle case
```

## Hardware
- Seeed XIAO ESP32-S3, a 502535 LiPo and 5 Kailh Choc v1 switches (no power button: the center key does it); optional ESP32-S3 Super Mini as the USB dongle. **Shopping list with links: [hardware/BUY.md](hardware/BUY.md)**. Parts: [hardware/BOM.md](hardware/BOM.md), wiring: [hardware/wiring.md](hardware/wiring.md).
- Enclosure: a 54 × 54 × 24 mm printed slab with five keys flush with the top (a round play/pause key inside four quarter-segment arrows), hidden screws and no power button. See [hardware/enclosure.md](hardware/enclosure.md).
- Dongle case: a 33 mm snap-together shell for the ESP32-S3 Super Mini, with a keyring loop and pinholes for BOOT/RST. See [hardware/dongle.md](hardware/dongle.md).

<p align="center"><img src="config-app/img/dongle.png" width="300" alt="PlayCube USB dongle case: a small rounded silver shell with a USB-C opening at the front and a keyring hole at the back"></p>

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
Get the files from the [latest release](https://github.com/abusayed0206/playcube/releases/latest): firmware, dongle firmware, Windows tray app, Android APK and print files.

1. Flash: hold BOOT, plug in, then run `espflash flash --chip esp32s3 playcube-firmware-v0.1.0.elf` (or write the `-merged.bin` at 0x0 with any ESP flasher).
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
