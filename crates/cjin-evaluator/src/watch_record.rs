use std::time::SystemTime;

impl super::Changes {
    pub(super) fn record(&self, timed: Vec<(String, Option<SystemTime>)>, name_event: bool) {
        let mut changed = self.changed.lock().unwrap_or_else(|e| e.into_inner());
        if name_event {
            let mut named = self.named.lock().unwrap_or_else(|e| e.into_inner());
            for (path, time) in &timed {
                named.entry(path.clone()).or_default().push(*time);
            }
        }
        changed.extend(timed);
    }
}

#[cfg(test)]
#[path = "watch_record_tests.rs"]
mod watch_record_tests;
