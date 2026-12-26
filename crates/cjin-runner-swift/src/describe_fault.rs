use cjin_runner::RunFault;

pub(super) fn describe_fault(fault: RunFault, swift: &str, root: &str) -> RunFault {
    match fault {
        RunFault::Stopped(kind, message) => RunFault::Stopped(kind, format!(
            "preparing {swift} package describe for {}: {message}", crate::shown(root)
        )),
        failed => failed,
    }
}

#[cfg(test)]
#[path = "describe_fault_tests.rs"]
mod tests;
