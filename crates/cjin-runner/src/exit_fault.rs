use crate::{git_fault::git_fault, GitRun};

pub(crate) fn exit_fault(args: &[&str], run: &GitRun) -> String {
    let exit = run.status.code().map_or_else(|| run.status.to_string(), |code| code.to_string());
    let stderr = String::from_utf8_lossy(&run.stderr);
    let detail = stderr.lines().rev().find(|line| !line.trim().is_empty()).map_or_else(String::new, |line| format!(": {line}"));
    git_fault(args, &format!("exited with {exit}{detail}"))
}

#[cfg(test)]
#[path = "exit_fault_tests.rs"]
mod tests;
