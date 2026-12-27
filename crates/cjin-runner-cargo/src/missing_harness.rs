use super::artifacts::Artifacts;
use cjin_runner::Ending;
use std::path::Path;

impl Artifacts {
    pub(super) fn build_output_missing(binary: &Path, target: &Path) -> super::RunError {
        let message = format!("Cargo reported {} in build folder {}, but the test program was missing.", binary.display(), target.display());
        let fault = cjin_cases::ToolFault::new("build-output-missing", "the same command, which builds it again").error(&message);
        super::RunError::from(Ending::Pending {
            message, fault: Some(fault), tracer_fault: false, tree_changed: false, retry_on_change: None, reads: Vec::new(),
        })
    }

    pub(super) fn missing_harness(binary: &Path) -> String {
        format!("{}: no Cargo output of this invocation's build is recorded for this harness, so what it was built from is unknown. Prove again.", binary.display())
    }
}
