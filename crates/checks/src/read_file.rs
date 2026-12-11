use toml::de::{DeTable, DeValue};
use toml::Spanned;

use crate::parsed_file::ParsedFile;
use crate::read_check::read_check;
use crate::to_problem::to_problem;
use crate::unknown_keys::unknown_keys;
use crate::value_error::ValueError;
use crate::{Check, CheckFile, Problem};

pub(crate) fn read_file(
    file: &CheckFile,
    parsed: &ParsedFile<'_>,
    in_repo: &dyn Fn(&str) -> bool,
) -> (Vec<Check>, Vec<Problem>) {
    let root = match &parsed.root {
        Ok(root) => root,
        Err(e) => {
            let syntax = ValueError {
                at: e.span().map_or(0, |span| span.start),
                what: e.message().to_string(),
                fix: "fix the TOML syntax".to_string(),
            };
            return (Vec::new(), vec![to_problem(&file.path, &parsed.lines, syntax)]);
        }
    };
    let mut errors = unknown_keys(root, &["check", "receipts"]);
    if let Err(e) = read_receipts::read_receipts(file, root) {
        errors.push(e);
    }
    let mut checks = Vec::new();
    for item in check_items(root, &mut errors) {
        let Some(table) = item.get_ref().as_table() else {
            errors.push(not_tables(item));
            continue;
        };
        match read_check(table, item.span().start, file, &parsed.lines, in_repo) {
            Ok(check) => checks.push(check),
            Err(found) => errors.extend(found),
        }
    }
    let problems = errors.into_iter().map(|e| to_problem(&file.path, &parsed.lines, e)).collect();
    (checks, problems)
}

fn check_items<'a, 'i>(root: &'a DeTable<'i>, errors: &mut Vec<ValueError>) -> &'a [Spanned<DeValue<'i>>] {
    match root.get("check") {
        None => &[],
        Some(value) => match value.get_ref().as_array() {
            Some(items) => items,
            None => {
                errors.push(not_tables(value));
                &[]
            }
        },
    }
}

fn not_tables(value: &Spanned<DeValue<'_>>) -> ValueError {
    ValueError {
        at: value.span().start,
        what: "`check` is not an array of tables".to_string(),
        fix: "write each check as a [[check]] table".to_string(),
    }
}

#[path = "read_receipts.rs"]
pub(crate) mod read_receipts;

#[cfg(test)]
#[path = "read_file_tests.rs"]
mod read_file_tests;
