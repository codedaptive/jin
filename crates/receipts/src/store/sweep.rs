//! `Store::sweep`: the paths the store sweep removed (spec s6 `ccjin clean`).
//!
//! No sibling unit tests: it returns `sweep_report`'s removed list, which lists and removes real files, which a
//! unit test may not. It is proved by `tests/zone/store_sweep.rs`.

use super::Store;

impl Store {
    /// Runs `sweep_report` with the same `max_age_ms` and `now_ms` and returns its `removed`: the removed files'
    /// paths relative to `.jin/`, `/`-separated, the logs first and then the moved files, each in name order. A
    /// failure is not listed; `sweep_report` gives the failures.
    pub fn sweep(&self, max_age_ms: u64, now_ms: u64) -> Vec<String> {
        self.sweep_report(max_age_ms, now_ms).removed
    }
}
