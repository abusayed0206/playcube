# Enclosure

A 54 × 54 × 24 mm slab with soft edges. The five keys sit flush with the top.

| File | What |
|---|---|
| [enclosure/playcube-plate-1-petg.3mf](enclosure/playcube-plate-1-petg.3mf) | Body, switch deck and base plate in PETG (~25 g), laid out with print settings |
| [enclosure/playcube-plate-2-pla.3mf](enclosure/playcube-plate-2-pla.3mf) | Keys in PLA (~7 g): orange center key, 4 off-white arrow keys |
| [enclosure/playcube.step](enclosure/playcube.step) | Whole assembly for CAD |

## Design
- **Top:** one flat slab. A 24 mm round play/pause key sits inside four quarter-segment arrow keys, with 0.5 mm seams, an engraved play/pause icon and outward chevrons on the arrows. The outer edge has a soft 1.2 mm round and the inner bezel a crisp 0.3 mm edge.
- **Switch deck:** the five Kailh Choc v1 switches clip into a separate 1.5 mm deck. You wire them on the bench, then drop the deck in and screw it onto the corner posts. The M2 screws hide under the keys.
- **Inside:** the XIAO ESP32-S3 sits with its USB-C lined up to the back opening. A 502535 LiPo goes beside it. A 1 mm hole over the charge LED shows charging.
- **No power button:** hold the center key 3 s to turn off, 1 s to turn on. The walls are plain and solid.
- **Base:** a full-size base plate held by 4 hidden M2 screws, with a fine V-seam where it meets the body. Rubber feet in corner recesses cover the screws.
- **Printing:** no supports. The body prints open side down, the keys face down, and the deck and base plate flat.
- **Checks:** no part clashes, the thinnest body wall is 1.57 mm, and the assembly steps play without collisions.
- **Stress tests (estimates, typical print):** arrow key corner at 20 N passes with factor 3.9, center key at 20 N with 4.2, center key side push at 10 N with 10.4 (target 2 each). Bottom-out pads under the keys take a hard jab on the deck instead of the legs.

## Test-print first
These sizes are first guesses:
- the key legs on a Choc v1 stem (snug, not forced)
- the 3.2 mm heat-set insert holes
- the charge-LED hole position

Print one arrow key and the deck first.

## Notes
- The up key's switch pins end about 0.9 mm above the XIAO's USB-C socket. Trim them flush after soldering and cover them with Kapton tape.
- Fold the wires in so none sit over a post or under the base-plate edge, because a pinched wire can short the battery.

**Safety:** a LiPo sits inside a closed plastic case. Use a cell with a protection circuit, don't leave a first build charging unattended, and have someone qualified check the wiring and enclosure before regular use.
