use super::cached::cached;
use crate::Cargo;

impl Cargo<'_> {
    pub(crate) fn ask_versions(&self, root: &str, reason: &str) -> Result<(), cjin_runner::StepFault> {
        self.rustc_of(root, "the Cargo build", reason)?;
        let mut memo = self.versions.lock().unwrap_or_else(|e| e.into_inner());
        cached(&mut memo, root, |answers| &mut answers.cargo, || {
            self.question(root, "the Cargo build", reason, "cargo", "-V")
        }).map(|_| ())
    }
}
