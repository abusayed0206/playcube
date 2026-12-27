# Shopping list (one cube + one dongle)

Everything to order so you only print (or have printed), flash and assemble at home.
Prices are rough, from late 2026 listings. Check the live page, the exact chip/size, and shipping before you pay.
Search links are used where a single listing would go stale fast (AliExpress, Amazon).

## Electronics

| Qty (buy) | Part | Must match | Germany / EU | AliExpress | Amazon.de |
|---|---|---|---|---|---|
| 1 (2) | **Seeed Studio XIAO ESP32-S3** (not "Sense", not a clone "Super Mini") | ESP32-S3R8, 8 MB flash, LiPo pads on the back | [BerryBase, ~9.90 €](https://www.berrybase.de/en/seeed-studio-xiao-esp32-s3-wifi-bluetooth-5.0-mesh-8mb-psram-dual-core-240-mhz-6-mb-flash-5v-019de2c9775872f985e5ef385c70decc) · [DigiKey DE](https://www.digikey.de/en/products/detail/seeed-technology-co-ltd/113991114/19285530) | [search](https://www.aliexpress.com/w/wholesale-seeed-xiao-esp32s3.html) | [search](https://www.amazon.de/s?k=Seeed+XIAO+ESP32S3) |
| 1 (2) | **ESP32-S3 Super Mini** (for the USB dongle; skip if every PC has Bluetooth) | chip ESP32-S3**FH4R2**, USB-C | [Tinytronics NL, ~6.75 €](https://www.tinytronics.nl/en/development-boards/microcontroller-boards/with-wi-fi/esp32-s3-supermini-development-board) | [search](https://www.aliexpress.com/w/wholesale-esp32-s3-super-mini.html) | [search](https://www.amazon.de/s?k=ESP32-S3+Super+Mini) |
| 1 (2) | **LiPo 502535**, 3.7 V, ~400 mAh, **with protection circuit (PCM)** | 35 × 25 × 5 mm max; 2 wires red/black | [eBay.de 502535](https://www.ebay.de/itm/406071225344) (check PCM) | [search](https://www.aliexpress.com/w/wholesale-502535-lipo-400mah.html) | [search](https://www.amazon.de/s?k=502535+LiPo+400mAh) |
| 5 (10) | **Kailh Choc v1 switch (PG1350)**, linear red or tactile brown | v1, **not** v2/PG1353 | [mechboards (EU duties paid)](https://mechboards.co.uk/products/kailh-low-profile-choc-switches-v1-red) · [splitkb (NL)](https://splitkb.com/products/kailh-low-profile-choc-switches) | [search](https://www.aliexpress.com/w/wholesale-kailh-choc-v1-pg1350.html) | [search](https://www.amazon.de/s?k=Kailh+Choc+v1) |
| 1 (10) | **Tactile switch 6 × 6 × 5 mm**, through-hole | 5 mm body height | [Reichelt search](https://www.reichelt.de/index.html?ACTION=446&SEARCH=taster+6x6x5) | [search](https://www.aliexpress.com/w/wholesale-tactile-switch-6x6x5.html) | [search](https://www.amazon.de/s?k=Taster+6x6x5+mm) |
| 6 + 2 | **Resistors 100 kΩ ×6, 220 kΩ ×2**, 1/4 W (a resistor kit covers both) | | [Reichelt search](https://www.reichelt.de/index.html?ACTION=446&SEARCH=widerstand+sortiment) | [search](https://www.aliexpress.com/w/wholesale-resistor-kit-1-4w.html) | [search](https://www.amazon.de/s?k=Widerstand+Sortiment+1%2F4W) |

## Hardware

| Qty (buy) | Part | Germany / EU | AliExpress | Amazon.de |
|---|---|---|---|---|
| 8 (50) | **M2 brass heat-set insert, 3 mm long** (for a 3.2 mm hole) | [Reichelt search](https://www.reichelt.de/index.html?ACTION=446&SEARCH=gewindeeinsatz+m2) | [search](https://www.aliexpress.com/w/wholesale-m2-heat-set-insert-3mm.html) | [search](https://www.amazon.de/s?k=Gewindeeinsatz+M2+3mm) |
| 4 | **M2 × 5 mm countersunk screw** (deck) | a mixed M2 kit covers both | [search](https://www.aliexpress.com/w/wholesale-m2-screw-kit.html) | [search](https://www.amazon.de/s?k=M2+Schrauben+Sortiment) |
| 4 | **M2 × 4 mm button-head screw** (base plate) | ↑ | ↑ | ↑ |
| 4 | **Rubber feet, 6 mm round, ~2 mm tall** | | [search](https://www.aliexpress.com/w/wholesale-rubber-feet-6mm-adhesive.html) | [search](https://www.amazon.de/s?k=Gummif%C3%BC%C3%9Fe+6mm+selbstklebend) |
| ~1 m | **30 AWG silicone wire**, 2 colors | | [search](https://www.aliexpress.com/w/wholesale-30awg-silicone-wire.html) | [search](https://www.amazon.de/s?k=30AWG+Silikon+Litze) |
| – | Kapton tape, 1.5 mm heat-shrink, double-sided foam tape | | [Kapton](https://www.aliexpress.com/w/wholesale-kapton-tape.html) | [Kapton](https://www.amazon.de/s?k=Kapton+Tape) |

## Printed parts
Files: [enclosure/](enclosure/). About 25 g PETG (body, deck, base plate) + 7 g PLA (keys, two colors).
- **Own printer:** print `playcube-plate-1-petg.3mf` and `playcube-plate-2-pla.3mf` as laid out. No supports.
- **No printer:** upload `playcube.step` (or the 3MFs) to a print service such as [JLC3DP](https://jlc3dp.com/) or [Craftcloud](https://craftcloud3d.com/). Ask for PETG/PLA, 0.2 mm layers, 3 walls.
- **Print one arrow key and the deck first** to test the key fit and the insert holes: those sizes are first guesses.

## Tools
Soldering iron (+ heat-set insert tip), flush cutters, wire stripper, small Phillips screwdriver, multimeter, tweezers, a USB-C data cable.
To flash: [espflash](https://github.com/esp-rs/espflash/releases) (download the release binary; no Rust needed).

## Cost
About 30–40 € for one cube + dongle, plus printing. The "buy" column adds spares (cheap parts come in packs, and a second XIAO/Super Mini/LiPo saves a reorder if one is damaged).

**Safety:** only use a LiPo with a protection circuit, check its polarity against the XIAO's BAT+/BAT− pads before soldering, and don't leave a first build charging unattended. Have someone qualified check the wiring and enclosure before regular use.
