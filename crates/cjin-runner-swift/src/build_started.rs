use crate::Swift;
use std::time::SystemTime;

impl Swift<'_> {
    pub(crate) fn build_started(&self, root: &str) -> Option<SystemTime> {
        self.built.lock().unwrap_or_else(|e| e.into_inner()).get(root).map(|(started, _)| *started)
    }
}
