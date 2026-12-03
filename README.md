# Alchemy Tower

Alchemy Tower is a cozy exploration and potion-making game about restoring an abandoned tower and reconnecting with the town around it.

You gather ingredients, learn recipes, help townsfolk, and unlock new tower floors. The focus is discovery, preparation, and gentle progression rather than combat.

## Gameplay

- Explore the tower, town, and surrounding wilds.
- Gather herbs and ingredients under different conditions.
- Brew potions through station-based alchemy.
- Complete town requests and build rapport with locals.
- Restore tower floors to unlock new spaces and routines.

## Goal

Turn the abandoned tower into a working magical home while learning the rhythms of the valley and expanding your recipe knowledge.

## Controls

- Use the on-screen arrows to move.
- Tap ACT beside an object, person, or route to interact.
- Tap BAG or JOURNAL to inspect carried items or notes, and PAUSE (or press
  Escape) for the shared menu: Resume, Settings, Save Game, Load Game, Exit to
  Menu and Exit Game. The title screen has Settings and Exit.
- Keyboard shortcuts are optional extras; every required action has a visible
  touch control.

## Current Scope

Playable exploration, gathering, brewing, requests, tower restoration, inventory flow, and save/load progression.

## Design Reference

`docs/alchemy_system_design.md` is the live specification for the brewing engine — element profiles, traits, quality bands, mastery, morph paths, and the instability fallback. Open work is tracked in `TODO.md`.

## Player settings and toolkit review

Settings is the shared toolkit page (`macroquad_toolkit::menu`), the same in
every WebHatchery game: master, music and effects volume, background muting,
fullscreen, Show FPS, screen shake, reduced motion and the game-specific Quiet
HUD toggle (stored in `GameSettings::flags`). Apply saves; Cancel discards;
Defaults restores preferences only, never game progress.

Reduced motion applies the toolkit policy and freezes local weather, marker and
alchemy animation, NPC sway and collapse flashing. Screen shake respects both
effect preferences. Native audio multiplies each effect's authored volume by
master and effects volume; browser audio remains disabled by the existing
startup implementation, so volume rows have no audible effect there. Browser
fullscreen requires a new tap after reload.

## UI screen briefs and support contract

The normal design canvas is 1280x720. The supported responsive range is 960x540
and larger in landscape. 1920x1080 is a wide-layout check. 640x360 landscape
has dedicated layouts for exploration, the shop, dialogue, rune drafts, the
request board, and the archive.
Other overlays and 360x640 portrait still use the scaled layout where applicable.

Exploration: the current decision is “what should I do next in this place?”
The dominant focus is the valley and the nearby target. The primary action is
the visible ACT prompt; vitality, time pressure, and the next objective stay
near the edges without competing with the world. Bag, Journal, and PAUSE are
separate visible touch controls. Area names appear briefly on arrival rather
than as a permanent title. Empty potion slots collapse to one discoverable
slot, while active potions remain available from the belt.
In short landscape the HUD places vitality, day and time, and Pause in a
single row. The goal and urgent warnings sit below it. Movement, Bag, and
Journal stay on the left. The potion belt sits above ACT on the right.

Brewing: the current decision is “what will this setup consume and produce?”
The dominant focus is the selected materials, slots, and predicted outcome.
Heat, stirs, timing, shortages, and BREW remain beside the setup; advanced
traits, mastery, and morph reasoning are supporting detail. Close is a separate
navigation action. At the minimum supported landscape size, the panel keeps its
readable fixed design geometry; smaller stress sizes are recorded as known
limitations pending the stacked overlay work.

Collection inspection: the current decision is “which carried item matters for
the work ahead?” The list is the supporting area and the selected detail is the
dominant comparison. Rows show name, held count, and only the warning that
affects selection; explicit uses and quality appear in the detail view.

Transactions: the current decision is “is this safe and affordable to buy or
sell?” The selected item, price, held/keep-stock warning, and explicit action
are kept together. Navigation and Close remain visually separate from the
trade decision.

The shop lays out directly in window coordinates down to 640x360 landscape.
The stock list and its page controls sit beside the selected item's details,
held count, price, and trade action. The coin balance and Close stay in the
header. The list shows fewer items per page in short windows.

Dialogue keeps the speaker's words in the main panel. When a conversation needs
more room, Previous and Next move between pages. Quest requirements and rewards
appear on the last page above Continue, with Close on the left.

At the rune workshop, selecting a draft previews the result and shows the
potion and rune it needs, including how many are held. Imbue spends those
items. Previous and Next browse drafts, and Close leaves the workshop.

The request board lets players inspect an entry before committing. Available
shows requests to accept or deliver, Active lists ongoing work, and Locked
shows why a request is unavailable. The selected request shows the required
items, quality, coin cost, and reward. Accept and Deliver return to the world.

The archive keeps its six tabs, entry list, and selected record in view.
Previous and Next browse the list. Details turns a longer record's pages
while keeping its costs or status in place. The transaction button remains
separate from the list.
