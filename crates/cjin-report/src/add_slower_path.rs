use crate::{Report, SlowerPath, SlowerReason};
use std::time::Duration;

impl Report {
    pub fn add_slower_path(&mut self, reason: SlowerReason, met: Duration) {
        match self.slower_paths.iter_mut().find(|path| path.reason == reason) {
            Some(path) => path.met = path.met.min(met),
            None => self.slower_paths.push(SlowerPath { reason, met }),
        }
    }
}
