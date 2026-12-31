use crate::{stop_text, Ending, RunError, StopKind};
use cjin_cases::TestCase;

pub fn declined(cases: &[&TestCase]) -> RunError {
    let id = cases.first().map_or("", |case| case.id.as_str());
    let stop = StopKind::PassedOver;
    RunError::from(Ending::NeverStarted { message: stop_text(stop, id), stop })
}

#[cfg(test)]
#[path = "declined_tests.rs"]
mod tests;
