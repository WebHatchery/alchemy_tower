# Alchemy Tower TODO

- [ ] **P1 — Finish short-landscape layouts.** Reflow the rune workshop, archive, and
  quest board at 640x360. Start with `src/ui_scale.rs` and the layout modules.
  Keep prices, selected items, confirmation, and Back/Cancel visible with matching hit bounds.

- [ ] **P1 — Exercise remaining transactional controls with agent-driven input.** Run the select ->
  inspect -> commit/cancel paths for the rune workshop, archive, and quest board in a local browser build.
  Fix reproduced duplicate actions, lost selection, or input passing through dialogs. Record the
  exact viewport and input sequence.

- [ ] **P2 — Finish the production/test boundary.** Move retained data-integrity and settled
  alchemy-algorithm suites from `src/alchemy/`, `src/data/`, and other source-local test modules
  into `tests/` through the existing library. Remove obsolete experimental/UI assertions under the
  current testing policy.

- [ ] **P2 — Document extracted gameplay and presentation modules.** Add missing purpose comments
  while completing the boundary migration, keeping ownership of state mutation, content validation,
  and layout explicit. Resolve same-scope shadowing in the touched modules.
