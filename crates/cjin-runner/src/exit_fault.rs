use crate::{exit_detail::exit_detail, git_fault::git_fault, GitRun, MetFault};

pub fn exit_fault(args: &[&str], run: &GitRun, met: std::time::Instant) -> MetFault {
    git_fault(args, met, &exit_detail(run))
}

#[cfg(test)]
#[path = "exit_fault_tests.rs"]
mod tests;
