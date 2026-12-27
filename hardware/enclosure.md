# Enclosure

A 60 × 60 × 40 mm cube with soft corners, printed in two plates.

| File | What |
|---|---|
| [enclosure/playcube-plate-1-petg.3mf](enclosure/playcube-plate-1-petg.3mf) | Body and lid in PETG, laid out with print settings |
| [enclosure/playcube-plate-2-pla.3mf](enclosure/playcube-plate-2-pla.3mf) | Keycaps in PLA (center play/pause cap plus 4 arrow caps) |
| [enclosure/playcube.step](enclosure/playcube.step) | Whole assembly for CAD |

## Design
- **Top:** a round D-pad on a 17 mm pitch, with a center cap and four quarter-ring arrow caps for Kailh Choc v1 switches. Each arrow cap has a raised arrow you can feel. On the inside, pockets thin the top plate to the 1.4 mm the Choc clips need. The body prints top-down with no supports.
- **Power button:** a flexing tab cut into the right wall (1.2 mm thick) presses a 6×6×5 mm tactile switch, which slides into a holder from below.
- **Lid:** screws on with 4× M2 screws into heat-set inserts. It has a cradle that lines the XIAO ESP32-S3's USB-C up with the back opening, and a low fence that keeps the 603040 LiPo off the XIAO.
- **Checks:** the model builds with no part clashes, and the thinnest body wall is 1.2 mm.

## Test-print first
These are guesses, not measurements:
- keycap legs (1.2 × 3 mm, 5.7 mm apart) for a Choc v1 stem
- the 3.2 mm heat-set insert holes
- the charge-LED light hole position

Print one keycap and one lid post before the full set.

**Safety:** a LiPo is inside a closed plastic case. Use a cell with a protection circuit, don't charge it unattended until you trust the build, and have someone qualified check the battery wiring and enclosure before regular use.
