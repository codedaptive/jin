//! The numbers a measure names, answered from a check index.

use crate::read_numbers::read_numbers;
use crate::{Check, CheckIndex, Kind, MeasureNumber};

impl CheckIndex<'_> {
    /// The numbers `check` names, by the rules `measure_numbers` states, from the index's files. A check that is not
    /// a measure parses nothing.
    pub fn measure_numbers(&self, check: &Check) -> Vec<MeasureNumber> {
        if check.kind != Kind::Measure {
            return Vec::new();
        }
        // read_checks already reported this check's problems and kept it, so none are found again; the errors are
        // discarded, so the 0 given for kind_at does not matter.
        self.with_check_table(check, |table, _| read_numbers(table, check.kind, 0, &mut Vec::new())).unwrap_or_default()
    }
}

#[cfg(test)]
#[path = "check_index_measure_numbers_tests.rs"]
mod check_index_measure_numbers_tests;
