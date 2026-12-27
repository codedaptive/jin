use super::started_line::started_line;
use super::Cargo;
use cjin_runner::commit_met;
use std::path::Path;

impl Cargo<'_> {
    pub(super) fn fill_target(&self, workspace: &Path, target: &Path) -> Result<(), cjin_runner::StepFault> {
        let Some(base) = &self.base else { return Ok(()) };
        let commit = commit_met(self.ctx.evaluator.top(), base)?;
        let from = self.fill_empty(workspace, target, &commit)?;
        let mut started = self.started.lock().unwrap_or_else(|e| e.into_inner());
        if !*started {
            let line = started_line(&commit, from.as_deref());
            self.notes.lock().unwrap_or_else(|e| e.into_inner()).insert(line);
            *started = true;
        }
        Ok(())
    }
}
