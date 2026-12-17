use crate::CliTing;
use std::path::PathBuf;

impl CliTing {
    /// Uses this program and repository top for every query.
    pub fn new(program: impl Into<PathBuf>, top: impl Into<PathBuf>) -> Self {
        Self { program: program.into(), top: top.into(), deadline: None, fresh_ok: std::sync::atomic::AtomicBool::new(false) }
    }

    /// Stops every call still running at `deadline` (the invocation's one deadline, `prove --within`).
    pub fn with_deadline(mut self, deadline: Option<std::time::Instant>) -> Self {
        self.deadline = deadline;
        self
    }
}
