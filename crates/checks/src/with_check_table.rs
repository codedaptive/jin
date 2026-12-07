//! Finds the check table a check `read_checks` returned was read from.

use toml::de::DeTable;

use crate::line_col::line_col;
use crate::{Check, CheckFile};

/// Calls `read` with the table of the `check` array, in the file of `files` whose path is `check.file`, whose `id`
/// value starts at the check's line and column, and with that file's text. `None` when no file has that path, the
/// file does not parse, or no table matches.
pub(crate) fn with_check_table<R>(
    files: &[CheckFile],
    check: &Check,
    read: impl FnOnce(&DeTable<'_>, &str) -> R,
) -> Option<R> {
    let file = files.iter().find(|file| file.path == check.file)?;
    let root = DeTable::parse(&file.text).ok()?;
    let tables = root.get_ref().get("check").and_then(|items| items.get_ref().as_array()).into_iter().flatten();
    let table = tables.filter_map(|item| item.get_ref().as_table()).find(|table| {
        table.get("id").is_some_and(|id| line_col(&file.text, id.span().start) == (check.line, check.col))
    })?;
    Some(read(table, &file.text))
}

#[cfg(test)]
#[path = "with_check_table_tests.rs"]
mod with_check_table_tests;
