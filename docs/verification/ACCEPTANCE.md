# Acceptance evidence

Reviewed 2026-09-21 after the responsive overlay and brewing-preview pass.

## Viewport matrix

- `ui_*_minimum.png`: supported 960x540 landscape overlays. Brewing, inventory,
  archive, shop, rune, journal, and gameplay samples were regenerated and
  visually checked for readable text, contained panels, and visible touch
  controls.
- `ui_*` overlay samples: 1280x720 design-size reference captures.
- `ui_gameplay_wide.png`: 1920x1080 wide capture.
- `ui_gameplay_stress.png`: 640x360 stress capture. This remains a known
  limitation: the design-sized HUD intentionally overlaps at this viewport
  until a dedicated stress-size reflow is implemented.

## Interaction coverage

State-transition and transaction behavior remains covered by the Rust test
suite, including brewing, archive records, inventory use, shop/quest delivery,
save/load, rune recipes, and failed brew recovery. The native Computer Use
helper did not expose the launched game window in this environment, so live
Windows touch select -> inspect -> commit coverage could not be performed and
is not claimed here.

The captures use the native Macroquad verification harness.

## Shop reflow

On 2026-11-26, the shop was checked at 1280x720, 960x540, and 640x360 using
the native capture harness. The 640x360 shop uses three stock rows, with
the selected item's price and held count next to the trade button.

Chromium with touch emulation used a 640x360 canvas and a local save seeded
at the Town Apothecary with 12 coins and an empty bag. Each balance and
inventory below was checked through Pause → Save in browser storage.

1. Tap Load Game → Browse shop → Next → Buy → Close. Moon Fern costs 18
   coins. The saved balance stayed at 12 with an empty bag.
2. Reopen Browse shop, tap Whisper Moss on the second row → Previous → Buy
   → Close. Previous on the first page preserved the selection. The saved
   balance was 5 with one Whisper Moss.
3. Reopen Browse shop, tap the Sell tab → Sell → Close. The saved balance
   was 9 with an empty bag.

## Pause and save recovery

At the same 640x360 browser canvas, the Pause panel kept all four buttons
and the wrapped error message visible. After a successful Pause → Save,
the browser test rejected writes to the save slot with a quota error.
Tapping Save displayed the error and preserved the previous save. The test
then restored writes, replaced the stored JSON with a malformed payload,
and tapped Load. The panel showed the parse error and kept the current
session available. Save recovered the slot with the same position, coins,
and inventory. Resume returned to gameplay, and a subsequent Sunleaf
purchase saved successfully.
