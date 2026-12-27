# Dongle case

A 21.8 × 32.7 × 9.6 mm snap-together case for the ESP32-S3 Super Mini dongle.

| File | What |
|---|---|
| [dongle/playcube-dongle.3mf](dongle/playcube-dongle.3mf) | Shell + base plate, ready to print (~5 g PETG, no supports) |
| [dongle/playcube-dongle.step](dongle/playcube-dongle.step) | CAD |

- **Shell:** matte silver, with a soft top edge and a round tail with a 3.2 mm keyring hole.
- **Base:** snaps in flush underneath. A fingernail notch at the back pops it out. Print it in orange as a separate job for the accent (the 3MF is one color).
- **Inside:** the board sits on two rails. A back stop takes the push when you plug in a cable, and two pegs hold it down.
- **Top:** 1.6 mm pinholes over BOOT and RST (use a paperclip to re-pair), and a 1.2 mm window over the LED.
- **Plugging in:** the board's USB-C socket stays open at the front. Use a short **data** cable: USB-C↔USB-C for newer PCs, USB-C↔USB-A for older ones. Charge-only cables won't work.

**Test-print first:** the board outline (18 × 22.5 mm), where the USB-C socket sits and the BOOT/RST/LED positions are based on one Super Mini maker. Boards differ, so check yours against the print before relying on it.
