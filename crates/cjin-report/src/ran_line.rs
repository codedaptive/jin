use crate::{reason_suffix, Ran};

impl Ran {
    pub(crate) fn line(&self) -> String {
        let time = match self.seconds {
            Some(seconds) => format!("{seconds:.2}s"),
            None => "unmeasured".into(),
        };
        format!(
            "ran {:<5} {time} {}{}",
            self.outcome,
            self.case.id,
            reason_suffix(self.reason.as_ref())
        )
    }
}
