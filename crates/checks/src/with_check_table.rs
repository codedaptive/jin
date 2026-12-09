//! Finds the check table a check `read_checks` returned was read from.

use toml::de::DeTable;

use crate::line_index::LineIndex;
use crate::{Check, CheckIndex};

impl<'a> CheckIndex<'a> {
    /// Calls `read` with the table of the `check` array, in the first file of the index whose path is `check.file`,
    /// whose `id` value starts at the check's line and column, and with that file's line index. `None` when no file
    /// has that path, the file does not parse, or no table matches.
    pub(crate) fn with_check_table<R>(
        &self,
        check: &Check,
        read: impl FnOnce(&DeTable<'a>, &LineIndex<'a>) -> R,
    ) -> Option<R> {
        let parsed = self.parsed(self.files.iter().position(|file| file.path == check.file)?);
        let at = *parsed.ids.get(&(check.line, check.col))?;
        let items = parsed.root.as_ref().ok()?.get("check")?.get_ref().as_array()?;
        Some(read(items.get(at)?.get_ref().as_table()?, &parsed.lines))
    }
}

#[cfg(test)]
#[path = "with_check_table_tests.rs"]
mod with_check_table_tests;
