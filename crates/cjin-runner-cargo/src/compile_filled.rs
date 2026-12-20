use super::{units_untracked::UnitsUntracked, Cargo};
use serde_json::Value;
use std::{collections::BTreeSet, path::Path};

impl Cargo<'_> {
    pub(super) fn compile_filled(
        &self, workspace: &Path, meta: &Value, ids: &[String], packages: &[String], kept: &[String], reason: &str,
    ) -> Result<(String, BTreeSet<String>, UnitsUntracked), String> {
        let first = self.compile(workspace, meta, ids, packages, reason);
        if first.is_err() && !kept.is_empty() && !cjin_runner::stop_requested() {
            if self.clean_packages(workspace, &workspace.join("Cargo.toml").display().to_string(), kept, reason).is_err() {
                return first;
            }
            return self.compile(workspace, meta, ids, packages, reason);
        }
        first
    }
}
