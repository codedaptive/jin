use super::artifacts::Artifacts;
use std::path::Path;

impl Artifacts {
    pub(super) fn missing_harness(binary: &Path) -> String {
        format!("{}: no Cargo output of this invocation's build is recorded for this harness, so what it was built from is unknown. Prove again.", binary.display())
    }
}
