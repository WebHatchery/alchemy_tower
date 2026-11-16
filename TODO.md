# Alchemy Tower TODO

Reviewed 2026-11-16 against the current source and project plans. Agent-only work,
ordered by priority: P1 fixes/reliability, then P2 improvements. Verification uses
local builds and agent-driven input; investigation items are not confirmed bugs.

- [ ] **P1 — Finish short-landscape layouts.** Reflow the HUD and shop, rune, archive, quest,
  dialogue, and save overlays at 640x360; start with `src/ui_scale.rs` and the `src/*_layout.rs`
  modules. Keep prices, selected items, confirmation, and Back/Cancel visible with matching hit
  bounds.

- [ ] **P1 — Exercise transactional controls with agent-driven input.** Run the select -> inspect ->
  commit/cancel paths for those overlays in a local browser build, including insufficient funds and
  failed save/load. Fix reproduced duplicate actions, lost selection, or input passing through
  dialogs; record the exact viewport and input sequence.

- [ ] **P2 — Finish the production/test boundary.** Move retained data-integrity and settled
  alchemy-algorithm suites from `src/alchemy/`, `src/data/`, and other source-local test modules
  into `tests/` through the existing library. Remove obsolete experimental/UI assertions under the
  current testing policy.

- [ ] **P2 — Document extracted gameplay and presentation modules.** Add missing purpose comments
  while completing the boundary migration, keeping ownership of state mutation, content validation,
  and layout explicit. Resolve same-scope shadowing in the touched modules.
