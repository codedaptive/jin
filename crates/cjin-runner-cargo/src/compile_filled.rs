use super::Cargo;
use std::path::Path;

impl Cargo<'_> {
    pub(super) fn compile_filled<T>(
        &self, workspace: &Path, kept: &[String], reason: &str, build: impl Fn() -> Result<T, String>,
    ) -> Result<T, String> {
        let first = build();
        if first.is_err() && !kept.is_empty() && !cjin_runner::stop_requested() {
            if self.clean_packages(workspace, &workspace.join("Cargo.toml").display().to_string(), kept, reason).is_err() {
                return first;
            }
            return build();
        }
        first
    }
}
