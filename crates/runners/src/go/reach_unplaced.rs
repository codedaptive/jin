//! `reach_unplaced`: the files go's test run reads by name, which Tessera cannot place (spec s13 `--reach`).
//!
//! No sibling unit tests: it holds a constant table and no logic; `reach/reach_unplaced_tests.rs` reads it through
//! the registry.

/// Files a go test reads by name with no import naming them, so a change to one sends a reach run whole:
/// `testdata/**` (`go help test`: "The go tool will ignore a directory named "testdata", making it available to hold
/// ancillary data needed by the tests").
pub(crate) const fn reach_unplaced() -> &'static [&'static str] {
    &["testdata/**"]
}
