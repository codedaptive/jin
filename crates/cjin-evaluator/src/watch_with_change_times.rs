use std::path::Path;
use std::time::SystemTime;

impl super::Changes {
    pub fn with_change_times(mut self, read: fn(&Path) -> Option<SystemTime>) -> Self {
        self.change_time = read;
        self
    }
}
