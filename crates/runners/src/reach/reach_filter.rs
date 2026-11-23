//! `reach_filter`: the test-file glob `ts affected --filter` is given for a check (spec s13 `--reach`).

use checks::Check;

use crate::run::reader_for;

/// The one glob cli gives `ts affected --filter` for the check's test files (one, because ts keeps only the last
/// `--filter`), in the glob form `reach_unplaced` describes. None when the check has no runner (a measure, drive or
/// model, an unregistered runner), is a `command` check, or its runner gives none. Every runner gives none, each for
/// its own reason: pytest, go and vitest need none, since Tessera's own test-file rule finds their `test_*`,
/// `*_test.*` and `.test.`/`.spec.` names; cargo has none because Tessera cannot place its unit tests, so its reach
/// run is `--bins --examples`, `--lib` when the package has a library, plus the `--test` target of each reached
/// `tests/<t>.rs` or `tests/<t>/main.rs`, and runs whole when unsure of the package or the package holds a doc test;
/// swift and junit have no reach command, so their reach run runs whole.
pub fn reach_filter(check: &Check) -> Option<String> {
    reader_for(check).ok()?.runner()?.reach_filter.map(str::to_owned)
}
