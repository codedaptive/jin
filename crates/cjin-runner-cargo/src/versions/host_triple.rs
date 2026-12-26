use crate::Cargo;
use cjin_runner::RunFault;

impl Cargo<'_> {
    pub(crate) fn host_triple(&self) -> Result<String, RunFault> {
        self.host.lock().unwrap_or_else(|e| e.into_inner()).clone().ok_or_else(|| {
            RunFault::Failed(cjin_cases::ToolFault::internal().error(
                "cargo: the host comes from a root's rustc -vV, asked before any build; no root has answered it",
            ))
        })
    }
}

#[cfg(test)]
#[path = "host_triple_tests.rs"]
mod tests;
