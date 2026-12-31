#[cfg(test)]
#[path = "failures_tests.rs"]
mod tests;

use crate::failure::Failure;
use cjin_cases::ToolFault;
use std::time::Instant;

pub(crate) fn failures(
    fatals: Vec<Failure>, refused: Option<String>, shut: Option<Instant>, build: Option<String>,
) -> Vec<Failure> {
    let refusal = refused.map(|line| Failure { fault: Some(ToolFault::internal()), at: shut, line });
    let build = build.map(|line| Failure { line, at: None, fault: None });
    fatals.into_iter().chain(refusal).chain(build).collect()
}
