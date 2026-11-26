# Alchemy Tower TODO

- [ ] **P2 — Finish the production/test boundary.** Move retained data-integrity and settled
  alchemy-algorithm suites from `src/alchemy/`, `src/data/`, and other source-local test modules
  into `tests/` through the existing library. Remove obsolete experimental/UI assertions under the
  current testing policy.

- [ ] **P2 — Document extracted gameplay and presentation modules.** Add missing purpose comments
  while completing the boundary migration, keeping ownership of state mutation, content validation,
  and layout explicit. Resolve same-scope shadowing in the touched modules.
