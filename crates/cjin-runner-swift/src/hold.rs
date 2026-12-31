use super::{Slot, TestBuilds};
use crate::{shown, started_line::started_line, working_place::working_place};
use std::path::PathBuf;

impl TestBuilds {
    pub fn hold(&self, root: &str) -> Result<PathBuf, cjin_runner::StepFault> {
        let mut slots = self.slots.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(slot) = slots.get(root) { return Ok(slot.path.clone()); }
        let folder = working_place(&self.top, &self.state, &self.fallback, &self.bound_faults)?;
        let path = folder.path().to_owned();
        let origin = self.fill(root, &path)?;
        let started = started_line(shown(root), self.commit.as_deref(), origin.as_ref().map(|r| r.commit.as_str()));
        slots.insert(root.into(), Slot { path: path.clone(), _folder: folder, started, origin, pending: None });
        Ok(path)
    }
}
