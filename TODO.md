# Alchemy Tower TODO

- [ ] **P1 — Reflow the archive.** Fit the tabs, lists, and details at 640x360
  and clear the list and footer overlap at 960x540. Keep costs, the selected
  entry, action, and Close visible with matching touch bounds.

- [ ] **P1 — Verify the reflowed archive in a browser.** Recheck the documented
  Archive Console transactions at 640x360 after the layout changes. Exercise
  tab switching, filtering, page navigation, and Close.

- [ ] **P2 — Finish the production/test boundary.** Move retained data-integrity and settled
  alchemy-algorithm suites from `src/alchemy/`, `src/data/`, and other source-local test modules
  into `tests/` through the existing library. Remove obsolete experimental/UI assertions under the
  current testing policy.

- [ ] **P2 — Document extracted gameplay and presentation modules.** Add missing purpose comments
  while completing the boundary migration, keeping ownership of state mutation, content validation,
  and layout explicit. Resolve same-scope shadowing in the touched modules.
