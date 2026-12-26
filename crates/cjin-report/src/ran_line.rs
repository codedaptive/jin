use crate::{reason_suffix, Ran};

impl Ran {
    pub(crate) fn line(&self) -> String {
        format!(
            "ran {:<5} {:.2}s {}{}",
            self.outcome,
            self.seconds,
            self.case.id,
            reason_suffix(self.reason.as_ref())
        )
    }
}
