# PlayCube: test and simulation report

Status as of 27 Dec 2026. Everything below was checked in CI or in CAD. **No hardware has been built yet.** Anything that needs a real board is listed under "Not verified yet".

## Summary
| Area | Result |
|---|---|
| Cube firmware (ESP32-S3) | Builds in CI |
| Dongle firmware (ESP32-S3 Super Mini) | Builds in CI |
| Windows host app | Builds in CI; 7 unit tests pass |
| Shared protocol (keys, chords, config) | 12 unit tests pass |
| Firmware in a simulated ESP32-S3 (Wokwi) | Simulator build passes; 11-step key scenario ready, runs once a `WOKWI_CLI_TOKEN` secret is added |
| Android app (TWA APK) | Builds in CI |
| Setup page | Live at https://playcube.sayed.app, works offline after the first visit |
| Enclosure CAD | No clashes; thinnest wall 1.57 mm; prints without supports |
| Enclosure stress tests | All 3 pass (estimates) |

## 1. Logic tests (CI, every push)
**Protocol, 12 tests.** These cover:
- tap, double-tap, hold and repeat timing;
- switch bounce ignored;
- Up+Down → battery with no volume steps, Left+Right → shutdown with no Prev/Next, and a chord released early fires nothing;
- center hold: no action at 2 s, off at 3 s, and the config can't remove off from that hold;
- config bytes: round-trip, and bad or short data is rejected;
- every one of the 17 actions has exactly one route (HID key, system key, host app, or local).

**Host app, 7 tests.**
- Serial framing: noise, frames split across reads, unknown actions dropped, every action survives the wire, battery frames clamped to 100 %.
- Seek math: paused vs playing, clock skew never seeks backwards, clamping to the seekable range, live streams.

## 2. Firmware simulation (Wokwi, ESP32-S3)
The real cube firmware is built with `--features wokwi`. That skips the radio and USB, which Wokwi doesn't model. It runs with five virtual keys on GPIO1–5. The scenario in [firmware/tests/buttons.test.yaml](firmware/tests/buttons.test.yaml) presses keys and checks the UART log for:

- Left tap → Previous; Center tap → Play/Pause; Center double → Mute
- Up held → repeating Volume +; Right held → Seek forward
- Up+Down → Battery; Left+Right 2 s → Shutdown
- Center 3 s → off

**To run it:** create a free CI token at wokwi.com, then add it as the repo secret `WOKWI_CLI_TOKEN`. Until then the job only checks that the simulator build compiles, and it does.

## 3. Enclosure (CAD, 3D Builds)
**Size:** 54 × 54 × 24 mm. Five flush keys, no power button, hidden M2 screws, separate switch deck.

**Stress tests.** These are estimates for a typical FDM print under a steady load. The target safety factor is 2 for each, chosen because keys get pressed thousands of times.

| Test | Load | Factor | Result |
|---|---|---|---|
| Arrow key, corner jab | 20 N | 3.9 | Pass |
| Center key, off-center press | 20 N | 4.2 | Pass |
| Center key, side push | 10 N | 10.4 | Pass |

The first design failed both press tests: the key legs split along print layers at about 22 N. Each key now has small bottom-out pads that land on the deck before the legs can lever.

**Desk drop (75 cm), hand estimate.** This isn't a simulation, because a static test can't model impact. The base-plate inserts should hold with roughly 2.5–5× margin. The likely damage is a key popping off its switch or a chipped corner.

**Not covered:** fatigue, heat, print defects, and whether the press and snap fits actually go together.

## 4. Power and connectivity estimates
| Item | Value | Source |
|---|---|---|
| Deep sleep (XIAO) + battery divider | ~14 µA + ~10 µA | Seeed spec; divider calculation |
| Awake with Bluetooth | ~25–85 mA | Espressif / Seeed typical figures |
| Idle timeout | 60 s (settable 10–255 s, or never) | firmware default |
| Battery life, 400 mAh | ~3–6 weeks, depending on use | estimate |
| First key after sleep | sent after ~0.5–1.5 s reconnect, never lost | wake-press replay |
| Dongle (ESP-NOW) latency | a few ms, even right after wake | no connection to set up |

**Battery %** shows in:
- Windows Settings → Bluetooth & devices (standard battery service, updated when the level changes);
- the tray app, over Bluetooth, USB and the dongle;
- the phone app;
- the cube itself: Up+Down blinks it.

## 5. Not verified yet (needs the real hardware)
1. Pairing and auto-reconnect on Windows, and that Windows shows the battery %.
2. USB wired mode and switching between USB and Bluetooth.
3. ESP-NOW dongle pairing and range.
4. Real deep-sleep current, which sets the actual weeks per charge. Measure it at the battery with a meter.
5. Wake-from-sleep on every key. If it's unreliable, fit the 100 kΩ external pull-ups.
6. Keycap fit on a real Choc v1 stem, the 3.2 mm insert holes and the LED hole position. Test-print one key and the deck first.
7. The tray app's seek, lock and shutdown on a real media session.

## 6. Safety
The cube holds a LiPo in a closed plastic case.
- Use a cell with a protection circuit, and check polarity before soldering.
- Keep wires clear of posts and edges.
- Don't leave a first build charging unattended.

Have someone qualified check the wiring and enclosure before regular use.
