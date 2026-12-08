//! The numbers a measure names, for a check `read_checks` returned.

use crate::{Check, CheckFile, CheckIndex, MeasureNumber};

/// The numbers `check` names, in file order: the `numbers` of the check table in `files` whose `id` value starts at
/// the check's line and column. Empty for a check that is not a measure, or when no table matches. `Check` carries
/// no numbers of its own; this is how a caller gets them, from the same files it gave `read_checks`. The one-shot
/// form of `CheckIndex::measure_numbers`: it builds an index per call, so it parses `check.file` again each time for a
/// measure; ask a `CheckIndex` for many checks.
pub fn measure_numbers(files: &[CheckFile], check: &Check) -> Vec<MeasureNumber> {
    CheckIndex::new(files).measure_numbers(check)
}

#[cfg(test)]
#[path = "measure_numbers_tests.rs"]
mod measure_numbers_tests;
