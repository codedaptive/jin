//! The numbers a measure names, for a check `read_checks` returned.

use toml::de::DeTable;

use crate::line_col::line_col;
use crate::read_numbers::read_numbers;
use crate::{Check, CheckFile, Kind, MeasureNumber};

/// The numbers `check` names, in file order: the `numbers` of the check table in `files` whose `id` value starts at
/// the check's line and column. Empty for a check that is not a measure, or when no table matches. `Check` carries
/// no numbers of its own; this is how a caller gets them, from the same files it gave `read_checks`.
pub fn measure_numbers(files: &[CheckFile], check: &Check) -> Vec<MeasureNumber> {
    if check.kind != Kind::Measure {
        return Vec::new();
    }
    let Some(file) = files.iter().find(|file| file.path == check.file) else {
        return Vec::new();
    };
    let Ok(root) = DeTable::parse(&file.text) else {
        return Vec::new();
    };
    let tables = root.get_ref().get("check").and_then(|items| items.get_ref().as_array()).into_iter().flatten();
    let table = tables.filter_map(|item| item.get_ref().as_table()).find(|table| {
        table.get("id").is_some_and(|id| line_col(&file.text, id.span().start) == (check.line, check.col))
    });
    // read_checks already reported this check's problems and kept it, so none are found again; the errors are
    // discarded, so the 0 given for kind_at does not matter.
    table.map(|table| read_numbers(table, check.kind, 0, &mut Vec::new())).unwrap_or_default()
}
