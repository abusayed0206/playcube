# Wiring (XIAO ESP32-S3)

```
              XIAO ESP32-S3 (top view, USB-C up)
               ┌───────[USB-C]───────┐
  CENTER  ──── │ D0  GPIO1      5V   │
  UP      ──── │ D1  GPIO2      GND  │ ──── all button commons
  DOWN    ──── │ D2  GPIO3      3V3  │ ──── 100k pull-ups (one per key)
  LEFT    ──── │ D3  GPIO4  D10 GPIO9│
  RIGHT   ──── │ D4  GPIO5  D9  GPIO8│
  (free)       │ D5  GPIO6  D8  GPIO7│ ──── battery divider midpoint
  (UART TX)    │ D6  GPIO43 D7 GPIO44│ (UART RX)  ← debug logs, optional
               └─────────────────────┘
                 BAT+  BAT-  (pads on the back)
```

- Each button connects its GPIO to **GND** when pressed. The firmware turns on the internal pull-ups. Also fit a **100 kΩ from each button GPIO to 3V3**: the internal pull-ups don't always hold in deep sleep, and without them the cube can wake by itself or fail to wake.
- **Battery**: LiPo + → (optional slide switch) → BAT+ pad. LiPo − → BAT− pad. The XIAO charges it over USB-C.
- **Battery sense**: BAT+ → 220 kΩ → D8 → 220 kΩ → GND. This draws about 10 µA all the time. That's fine for a 500 mAh cell, but use 1 MΩ + 1 MΩ if you want lower.
- **LED**: the XIAO's built-in user LED (GPIO21) blinks the battery level. The charge LED shows charging.
- Button order must match `protocol::Button`: Center, Up, Down, Left, Right → D0…D4. There is no power button: hold Center 3 s for off, 1 s for on.

## Flashing
The firmware takes over the USB port for wired mode. To flash, **hold BOOT, plug in USB, release BOOT**, then run:
```
espflash flash --chip esp32s3 playcube-firmware
```
(The ELF comes from the GitHub Actions artifact. Install espflash with `cargo install espflash`, or download the release binary.)
