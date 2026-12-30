use crate::call_store::CallStore;
use cjin_rows::WatchMode;

impl CallStore<'_> {
    pub(super) fn deferred(&self) -> bool {
        matches!(self.mode, WatchMode::Files | WatchMode::Directories)
    }
}
