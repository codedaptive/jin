use super::inputs_not_known::inputs_not_known;
use cjin_cases::TestCase;
use std::path::Path;

pub(crate) fn untold_note(programs: &[&Path], cases: &[&TestCase]) -> String {
    let ids = cases.iter().map(|case| case.id.as_str()).collect::<Vec<_>>().join(", ");
    inputs_not_known(programs, &format!("results cover every tracked file for {ids}"))
}

#[cfg(test)]
#[path = "untold_note_tests.rs"]
mod tests;
