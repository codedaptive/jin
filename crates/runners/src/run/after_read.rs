//! `after_read`: a run's outcome after its covered code is read again where it ran.
//!
//! It reads real files through `hash_after`, so it has no unit tests; tests/run_check proves it.

use std::path::Path;

use checks::Check;
use receipts::Outcome;

use super::{broken::broken, hash_after::hash_after, stood_still::stood_still};
use crate::cover::{covered_changes, CoveredCode};

/// Reads `root` again over `package` (`hash_after`) and gives `outcome` as `stood_still` leaves it against `before`,
/// naming the covered paths that differ (`covered_changes`), with the after hash. A read that fails is `broken` with
/// the read's error, keeping `outcome`'s exit code, and no after hash.
pub(crate) fn after_read(
    root: &Path,
    check: &Check,
    before: &CoveredCode,
    package: &[String],
    outcome: Outcome,
) -> (Outcome, Option<String>) {
    match hash_after(root, check, package) {
        Ok((after, entries)) => (
            stood_still(outcome, &before.hash, &after, || covered_changes(&before.entries, &entries, check, package)),
            Some(after),
        ),
        Err(error) => {
            (broken(format!("could not read the covered code after the run: {error}"), outcome.exit_code), None)
        }
    }
}
