#[cfg(test)]
#[path = "too_many_tests.rs"]
mod tests;

use cjin_runner::{Ending, MetFault, RunError};

pub(super) fn too_many(id: &str, kept: usize, asked: usize, message: &str, fault: Option<&MetFault>) -> RunError {
    let tests = if asked == 1 { "test" } else { "tests" };
    let reason = fault.map_or(message, |f| f.cause.as_str());
    let cause = format!("{id}: the runner handed back {kept} results for {asked} {tests} after {reason}; none is kept");
    RunError::from(Ending::Fatal(cjin_cases::ToolFault::internal().error(&cause)))
}
