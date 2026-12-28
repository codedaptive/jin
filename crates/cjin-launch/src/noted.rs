#[cfg(test)]
#[path = "noted_tests.rs"]
mod tests;

use cjin_cases::TestCase;
use cjin_runner::{Ending, RunError};
use std::collections::BTreeMap;
use std::sync::{Mutex, PoisonError};
use std::time::Instant;

pub(crate) fn noted<T>(
    returned: &Mutex<BTreeMap<String, Instant>>, unit: &[&TestCase], outcome: Result<T, RunError>,
) -> Result<T, RunError> {
    if matches!(&outcome, Err(RunError { ending: Ending::Fatal(_) | Ending::Unfinished { .. }, .. })) {
        let at = Instant::now();
        let mut returned = returned.lock().unwrap_or_else(PoisonError::into_inner);
        returned.extend(unit.iter().map(|case| (case.id.clone(), at)));
    }
    outcome
}
