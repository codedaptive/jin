//! The numbers a measure names, for a check `read_checks` returned.

use crate::read_numbers::read_numbers;
use crate::with_check_table::with_check_table;
use crate::{Check, CheckFile, Kind, MeasureNumber};

/// The numbers `check` names, in file order: the `numbers` of the check table in `files` whose `id` value starts at
/// the check's line and column. Empty for a check that is not a measure, or when no table matches. `Check` carries
/// no numbers of its own; this is how a caller gets them, from the same files it gave `read_checks`.
pub fn measure_numbers(files: &[CheckFile], check: &Check) -> Vec<MeasureNumber> {
    if check.kind != Kind::Measure {
        return Vec::new();
    }
    // read_checks already reported this check's problems and kept it, so none are found again; the errors are
    // discarded, so the 0 given for kind_at does not matter.
    with_check_table(files, check, |table, _| read_numbers(table, check.kind, 0, &mut Vec::new())).unwrap_or_default()
}

#[cfg(test)]
#[path = "measure_numbers_tests.rs"]
mod measure_numbers_tests;
