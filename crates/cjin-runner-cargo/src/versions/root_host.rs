use crate::Cargo;
use cjin_runner::{MetFault, StepFault};

impl Cargo<'_> {
    pub(crate) fn root_host(&self, root: &str, reason: &str) -> Result<String, StepFault> {
        let host = parse_host(&self.rustc_of(root, "cargo metadata", reason)?)?;
        *self.host.lock().unwrap_or_else(|e| e.into_inner()) = Some(host.clone());
        Ok(host)
    }
}

fn parse_host(answer: &str) -> Result<String, StepFault> {
    answer.lines().find_map(|line| line.strip_prefix("host: ")).map(str::to_owned)
        .ok_or_else(|| StepFault::Tool(MetFault::new("rustc", "rustc -vV", "printed no host: line", "tool-failed", std::time::Instant::now())))
}

#[cfg(test)]
#[path = "root_host_tests.rs"]
mod tests;
