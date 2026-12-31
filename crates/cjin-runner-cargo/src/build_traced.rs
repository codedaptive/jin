use super::lock_stale::lock_stale;
use super::{units_untracked::UnitsUntracked, Cargo};
use serde_json::Value;
use std::{collections::BTreeSet, path::Path, time::Instant};

impl Cargo<'_> {
    pub(super) fn build_traced(&self, workspace: &Path, meta: &Value, args: &[String], packages: &[String],
        keep: &[String], env: &[(String, String)], reason: &str, end: Option<Instant>) -> Result<(String, BTreeSet<String>, UnitsUntracked), String> {
        let manifest = workspace.join("Cargo.toml").display().to_string();
        let mut cleaned = BTreeSet::new();
        loop {
            let (out, missing, unobserved, untracked) = self.build_once(workspace, meta, args, packages, keep, env, reason, end).map_err(lock_stale)?;
            if missing.is_empty() {
                return Ok((out, unobserved, untracked));
            }
            let missing: Vec<_> = missing.into_iter().collect();
            for package in &missing {
                if !cleaned.insert(package.clone()) {
                    return Err(format!("no matching traced build reads after rebuilding {package}"));
                }
            }
            self.clean_packages(workspace, &manifest, &missing, reason, end)?;
        }
    }
}
