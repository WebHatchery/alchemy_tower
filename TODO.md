# Alchemy Tower TODO

- [ ] **P1 — Make morph process requirements reachable.** Reconcile branches
  whose heat, stir count, or timing conflicts with the base recipe's clean-brew
  requirements. Verify the intended branch behavior with the brewing resolver
  and add a headless guard against future conflicts.

- [ ] **P2 — Finish the production/test boundary.** Move the remaining data-integrity
  suites and settled alchemy-algorithm tests into `tests/` through the game library.
  Use `validate_embedded_content` for checks of the complete authored bundle.
  Remove obsolete experimental and UI assertions under the current testing policy.

- [ ] **P2 — Document extracted gameplay and presentation modules.** Add missing purpose comments
  while completing the boundary migration, keeping ownership of state mutation, content validation,
  and layout explicit. Resolve same-scope shadowing in the touched modules.
