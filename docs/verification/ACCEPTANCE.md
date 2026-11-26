# Acceptance evidence

Reviewed 2026-09-21 after the responsive overlay and brewing-preview pass.

## Viewport matrix

- `ui_*_minimum.png`: supported 960x540 landscape overlays. Brewing, inventory,
  archive, shop, rune, journal, and gameplay samples were regenerated and
  visually checked for readable text, contained panels, and visible touch
  controls.
- `ui_*` overlay samples: 1280x720 design-size reference captures.
- `ui_gameplay_wide.png`: 1920x1080 wide capture.
- `ui_gameplay_stress.png` and `ui_toasts_stress.png` show the compact exploration
  HUD and event feedback at 640x360.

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

Holding ACT for 180 ms then releasing at the same coordinates reproduced
an accidental Sunleaf purchase before the fix. After the change, releasing
opened the shop and Close left the original 12 coins and empty inventory
intact. Repeating the held press followed by a separate Buy tap bought
exactly one Sunleaf.

## Exploration HUD

The native gameplay and event-toast captures were checked at 640x360,
960x540, and 1280x720. At 640x360, the clock clears Pause, the goal clears
Bag and Journal, and the potion controls clear ACT.

In Chromium at 640x360, a save at the apothecary with 19 vitality and eight
potions showed the vitality warning. Two taps in the rightmost potion slot
drank Soothing Tonic and then Field Poultice as the belt shrank. Pause → Save
confirmed that both potions were gone and vitality increased. Bag and
Journal opened and closed, ACT opened the shop for a purchase, and holding
Right moved the player. After resizing to 960x540, tapping the sixth slot
drank Healing Draught and Pause → Save confirmed that it was spent.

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

## Dialogue

Native captures at 640x360, 960x540, and 1280x720 showed the speaker, full
opening text, reward, Continue, and Close. A 640x360 Chromium touch run
loaded beside Mira with a Fine Healing Draught and an earned archive
reaction. The longer conversation fit across two pages.

1. Tap ACT → Next → Previous → Next → Close. Pause → Save showed no accepted
   quest, spoken reaction, or balance change.
2. Reopen ACT → Next → Continue → Close. The save contained one accepted
   request and still held the draught.
3. Reopen ACT → Continue → Close. The save showed the completed request,
   the draught spent, and the balance increased from 12 to 42 coins.

## Rune workshop

Native captures at 640x360, 960x540, and 1280x720 showed the selected draft,
both input quantities, the effect description, and Imbue and Close. The
workbench draws over the world without drawing the exploration HUD. This
also cleared the black text seen in the first native 960x540 capture.

At 640x360 in Chromium, the save started at the Rune Workbench with the
ingredients for every draft. Tap ACT → Next → Second Spring Tonic twice
→ Close. Pause → Save showed the starting inventory and no imbuement
milestone. Reopen ACT → Next → Second Spring Tonic → Imbue → Close.
The save showed one Verdant Restorative and one Echo Rune spent, one
Second Spring Tonic added, and one imbuement milestone. A browser resize
to 960x540 retained the selected draft and its readable cost.

## Request board

Native captures at 640x360, 960x540, and 1280x720 showed the selected ready
order, item and quality requirements, reward, Deliver, and Close. At 640x360
in Chromium, the save started at the board with a Serviceable Healing
Draught and Roadside Lanterns already active.

1. Tap ACT → Locked → Next → second row, then Active. Both tabs showed the
   selected request without a transaction button.
2. Tap Available → Next → Previous → Restorative Shelves twice → Close.
   Pause → Save showed the original inventory, balance, and active request.
3. Reopen ACT → Accept. The board closed and the save showed Restorative
   Shelves started with the draught untouched.
4. Reopen ACT → Deliver. The board closed and the save showed one draught
   spent, the repeatable request on cooldown, and the balance at 40 coins
   after a 28-coin payout.

## Archive transactions

At 640x360 in Chromium, start at the Archive Console with 100 coins, two
Healing Draughts, one Starlight Shard, and the prerequisites for
reconstruction. Check each result through Close → Pause → Save.

1. Open ACT → Disassembly and tap Healing Draught twice, then close.
   Inventory and coins stayed at their starting values.
2. Reopen ACT → Disassembly → Disassemble. One draught was spent and the
   save gained one Sunleaf and one Whisper Moss.
3. Reopen ACT → Duplication, tap Whisper Moss twice, and close. Inventory
   and coins stayed unchanged.
4. Reopen ACT → Duplication → Duplicate twice. The first tap copied one
   Whisper Moss for 14 coins and one shard. The second tap, with no shard,
   left the save unchanged.
5. Reopen ACT → Reconstruct and tap the former button position again.
   The save contained one archive revelation and unchanged stock.

The 960x540 native Disassembly and Duplication captures show the last list
row clear of the navigation and action buttons. The 640x360 native
Experiments capture shows all six tabs and separate Filter and Details
controls. In Chromium at 640x360, the transaction checks passed again
after the reflow. The run also used Next, selected an experiment, tapped
Details and Filter, and opened Mastery and Morphs before closing the archive.
