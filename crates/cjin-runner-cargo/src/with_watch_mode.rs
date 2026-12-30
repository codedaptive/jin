use crate::Cargo;
use cjin_rows::WatchMode;

impl Cargo<'_> {
    pub fn with_watch_mode(mut self, mode: WatchMode) -> Self {
        self.store.mode = mode;
        self
    }
}

#[cfg(test)]
#[path = "with_watch_mode_tests.rs"]
mod tests;
