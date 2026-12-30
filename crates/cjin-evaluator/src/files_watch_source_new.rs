use std::collections::BTreeSet;
use std::sync::{Arc, Mutex};

impl super::FilesWatchSource {
    pub fn new(tracked: &BTreeSet<String>) -> Self {
        Self { active: Mutex::new(None), tracked: Arc::new(tracked.clone()) }
    }
}
