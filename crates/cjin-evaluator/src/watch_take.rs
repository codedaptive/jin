use cjin_rows::WatchedChanges;

impl super::Changes {
    pub fn take(&self) -> WatchedChanges {
        std::thread::sleep(std::time::Duration::from_millis(60));
        self.drain()
    }
}
