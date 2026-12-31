use super::StoreCall;
use std::path::PathBuf;

impl StoreCall {
    pub(crate) fn set_aside_to_name(&self) -> Option<(PathBuf, PathBuf)> {
        if !self.reporting {
            return None;
        }
        self.set_aside.lock().unwrap_or_else(|e| e.into_inner()).clone().map(|s| (s.old, s.new))
    }
}
