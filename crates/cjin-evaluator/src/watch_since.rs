use cjin_rows::WatchedChanges;
use std::time::SystemTime;

impl super::Changes {
    pub fn since(&self, started: SystemTime) -> WatchedChanges {
        std::thread::sleep(std::time::Duration::from_millis(60));
        self.seen(started)
    }
}
