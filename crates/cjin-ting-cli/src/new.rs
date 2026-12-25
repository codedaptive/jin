use crate::CliTing;
use std::path::PathBuf;
use std::time::Duration;

impl CliTing {
    pub fn new(program: impl Into<PathBuf>, top: impl Into<PathBuf>) -> Self {
        Self {
            program: program.into(),
            top: top.into(),
            deadline: None,
            watchers: std::sync::Mutex::new(Vec::new()),
            window: std::sync::OnceLock::new(),
            synced: std::sync::atomic::AtomicBool::new(false),
            indexed: std::sync::atomic::AtomicBool::new(false),
            idle: std::sync::Mutex::default(),
            catch_up: crate::CATCH_UP,
            idle_floor: crate::idle_pause::IDLE_FLOOR,
            ready_bound: crate::READY_BOUND,
            question_bound: crate::QUESTION_BOUND,
            call_end: std::sync::Arc::default(),
        }
    }

    pub fn with_ready_bound(mut self, bound: Duration) -> Self {
        self.ready_bound = bound;
        self
    }

    pub fn with_question_bound(mut self, bound: Duration) -> Self {
        self.question_bound = bound;
        self
    }

    pub fn with_deadline(mut self, deadline: Option<std::time::Instant>) -> Self {
        self.deadline = deadline;
        self
    }

    pub fn with_catch_up(mut self, catch_up: std::time::Duration) -> Self {
        self.catch_up = catch_up;
        self
    }

    pub fn with_idle_floor(mut self, floor: Duration) -> Self {
        self.idle_floor = floor;
        self
    }
}
