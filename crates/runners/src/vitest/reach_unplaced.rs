//! `reach_unplaced`: the files vitest reads by name.
//!
//! No sibling unit tests: a constant table, read through the registry by `reach/reach_unplaced_tests.rs`.

/// The files vitest itself reads by name, with no import naming them, so a change to one sends a reach run whole:
/// `vitest.config.*` and `vite.config.*` (vitest docs, "Configuring Vitest": vitest reads vite.config, and
/// vitest.config takes priority), `vitest.workspace.*` (vitest docs, "Workspace"), `__snapshots__/**` (vitest docs,
/// "Snapshot": snapshots are files beside the test, read by name) and `__mocks__/**` (vitest docs, "Mocking": a
/// `__mocks__` folder is read by name for automocks).
pub(crate) const fn reach_unplaced() -> &'static [&'static str] {
    &["vitest.config.*", "vite.config.*", "vitest.workspace.*", "__snapshots__/**", "__mocks__/**"]
}
