use std::collections::BTreeSet;
use std::sync::Arc;

impl super::FilesWatchSource {
    pub fn tracking(mut self, tracked: &BTreeSet<String>) -> Self {
        self.tracked = Some(Arc::new(tracked.clone()));
        self
    }
}
