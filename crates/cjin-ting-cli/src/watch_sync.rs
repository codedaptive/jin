use crate::CliTing;
use std::process::Child;
use std::time::Instant;

impl CliTing {
    pub(crate) fn watch_sync(&self, mut child: Child, mut family: cjin_runner::Family, until: Option<Instant>) {
        let mut watchers = self.watchers.lock().unwrap_or_else(|e| e.into_inner());
        watchers.retain(|handle| !handle.is_finished());
        watchers.push(std::thread::spawn(move || {
            let _ = family.wait(&mut child, until);
        }));
    }
}
