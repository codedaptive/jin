use crate::Cargo;
use cjin_runner::{MetFault, StepFault};

impl Cargo<'_> {
    pub(crate) fn host_triple(&self) -> Result<String, StepFault> {
        self.host.lock().unwrap_or_else(|e| e.into_inner()).clone().ok_or_else(|| {
            StepFault::Tool(MetFault {
                met: std::time::Instant::now(), fault: cjin_cases::ToolFault::internal(),
                cause: "cargo: the host comes from a root's rustc -vV, asked before any build; no root has answered it".into(),
            })
        })
    }
}

#[cfg(test)]
#[path = "host_triple_tests.rs"]
mod tests;
