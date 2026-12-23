use crate::{run_why::run_why, Ran};

impl Ran {
    pub(crate) fn line(&self) -> String {
        format!(
            "ran {:<5} {:.2}s {}{}",
            self.outcome,
            self.seconds,
            self.case.id,
            run_why(&self.why_error).map_or_else(String::new, |why| format!(" ({why})"))
        )
    }
}
