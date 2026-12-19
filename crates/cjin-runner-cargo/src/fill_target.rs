use super::started_line::started_line;
use super::Cargo;
use cjin_runner::commit_of;
use std::path::Path;

impl Cargo<'_> {
    pub(super) fn fill_target(&self, workspace: &Path, target: &Path) -> Result<(), String> {
        let Some(base) = &self.base else { return Ok(()) };
        let commit = commit_of(self.ctx.evaluator.top(), base);
        let from = match commit.as_deref() {
            Some(sha) => self.fill_empty(workspace, target, sha)?,
            None => None,
        };
        let mut started = self.started.lock().unwrap_or_else(|e| e.into_inner());
        if !*started {
            let line = started_line(commit.as_deref().unwrap_or(base), from.as_deref());
            self.notes.lock().unwrap_or_else(|e| e.into_inner()).insert(line);
            *started = true;
        }
        Ok(())
    }
}
