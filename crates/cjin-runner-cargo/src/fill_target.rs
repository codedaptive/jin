use super::stale_sources::stale_sources;
use super::started_line::started_line;
use super::Cargo;
use cjin_runner::commit_of;
use serde_json::Value;
use std::path::Path;

impl Cargo<'_> {
    pub(super) fn fill_target(&self, workspace: &Path, meta: &Value, reason: &str, end: Option<std::time::Instant>) -> Result<Vec<String>, String> {
        let target = Path::new(meta["target_directory"].as_str().ok_or("missing target directory")?);
        let Some(base) = &self.base else { return Ok(vec![]) };
        let commit = commit_of(self.ctx.evaluator.top(), base, end);
        let from = match commit.as_deref() {
            Some(sha) => self.fill_empty(workspace, target, sha, end)?,
            None => None,
        };
        let mut started = self.started.lock().unwrap_or_else(|e| e.into_inner());
        if !*started {
            let line = started_line(commit.as_deref().unwrap_or(base), from.as_ref().map(|(sha, _)| sha.as_str()));
            self.notes.lock().unwrap_or_else(|e| e.into_inner()).insert(line);
            *started = true;
        }
        drop(started);
        let Some((_, sources)) = from else { return Ok(vec![]) };
        let (stale, kept) = stale_sources(meta, sources.as_ref(), self.ctx.evaluator);
        if !stale.is_empty() {
            self.clean_packages(workspace, &workspace.join("Cargo.toml").display().to_string(), &stale, reason, end)?;
        }
        Ok(kept)
    }
}
