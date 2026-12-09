//! `LeftOut::holds`: whether jj's `@` holds a path or anything under it.

use super::left_out_type::LeftOut;

impl LeftOut {
    /// Whether `@` holds `path` itself or anything under it.
    pub(crate) fn holds(&self, path: &str) -> bool {
        self.held.iter().any(|held| held == path || held.strip_prefix(path).is_some_and(|rest| rest.starts_with('/')))
    }
}
