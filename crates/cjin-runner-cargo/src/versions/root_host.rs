use crate::Cargo;
use cjin_runner::{tool_fault_lines, RunFault};

impl Cargo<'_> {
    pub(crate) fn root_host(&self, root: &str, reason: &str) -> Result<String, RunFault> {
        let host = parse_host(&self.rustc_of(root, "cargo metadata", reason)?)?;
        *self.host.lock().unwrap_or_else(|e| e.into_inner()) = Some(host.clone());
        Ok(host)
    }
}

fn parse_host(answer: &str) -> Result<String, RunFault> {
    answer.lines().find_map(|line| line.strip_prefix("host: ")).map(str::to_owned)
        .ok_or_else(|| RunFault::Failed(tool_fault_lines("rustc", "rustc -vV", "printed no host: line", "tool-failed")))
}

#[cfg(test)]
#[path = "root_host_tests.rs"]
mod tests;
