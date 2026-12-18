use crate::CliTing;
use std::path::PathBuf;

impl CliTing {
    pub fn new(program: impl Into<PathBuf>, top: impl Into<PathBuf>) -> Self {
        Self {
            program: program.into(),
            top: top.into(),
            deadline: None,
            window: std::sync::OnceLock::new(),
            catch_up: crate::CATCH_UP,
        }
    }

    /// Stops every call still running at `deadline` (the invocation's one deadline, `prove --within`).
    pub fn with_deadline(mut self, deadline: Option<std::time::Instant>) -> Self {
        self.deadline = deadline;
        self
    }

    /// Gives Ting `catch_up` to catch up with the working tree before its answer is refused (ruling 92).
    pub fn with_catch_up(mut self, catch_up: std::time::Duration) -> Self {
        self.catch_up = catch_up;
        self
    }
}
