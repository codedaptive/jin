use super::cached::cached;
use crate::Cargo;

impl Cargo<'_> {
    pub(super) fn rustc_of(&self, root: &str, stopped: &str, reason: &str) -> Result<String, cjin_runner::StepFault> {
        let mut memo = self.versions.lock().unwrap_or_else(|e| e.into_inner());
        cached(&mut memo, root, |answers| &mut answers.rustc, || {
            self.question(root, stopped, reason, "rustc", "-vV")
        })
    }
}
