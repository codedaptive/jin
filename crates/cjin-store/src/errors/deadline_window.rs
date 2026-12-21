use super::Deadline;
use std::time::Duration;

impl Deadline {
    pub fn window(&self, total: Duration) {
        *self.window.lock().unwrap_or_else(|e| e.into_inner()) = Some(total);
    }
}

#[cfg(test)]
#[path = "deadline_window_tests.rs"]
mod tests;
