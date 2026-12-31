use std::time::Duration;

impl super::Changes {
    pub fn with_mark_deadline(mut self, deadline: Duration) -> Self {
        self.mark_deadline = deadline;
        self
    }
}
