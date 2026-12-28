use crate::{git_args::git_args, MetFault};
use cjin_cases::ToolFault;
use std::time::Instant;

pub(crate) fn git_fault(args: &[&str], met: Instant, reason: &str) -> MetFault {
    MetFault {
        met,
        fault: ToolFault::new("git", "the same command once git answers"),
        cause: format!("git {}: {reason}", git_args(args)),
    }
}

#[cfg(test)]
#[path = "git_fault_tests.rs"]
mod tests;
