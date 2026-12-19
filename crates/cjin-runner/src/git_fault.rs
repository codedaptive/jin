pub(crate) fn git_fault(args: &[&str], reason: &str) -> String {
    format!("4:git {}: {reason}; tool fault: git; slower path: the same command once git answers", crate::git_args::git_args(args))
}

#[cfg(test)]
#[path = "git_fault_tests.rs"]
mod tests;
