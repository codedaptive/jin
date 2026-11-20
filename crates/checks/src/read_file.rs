//! Reads one check file: its TOML, its top level and each check table.

use toml::de::{DeTable, DeValue};
use toml::Spanned;

use crate::as_bool::as_bool;
use crate::read_check::read_check;
use crate::read_field::read_field;
use crate::to_problem::to_problem;
use crate::unknown_keys::unknown_keys;
use crate::value_error::ValueError;
use crate::{Check, CheckFile, Problem};

/// The sound checks of `file` in the order written, and every problem in it. A file that is not TOML gives the
/// parser's message at its span and no checks. `in_repo` is passed on to each check.
pub(crate) fn read_file(file: &CheckFile, in_repo: &dyn Fn(&str) -> bool) -> (Vec<Check>, Vec<Problem>) {
    let root = match DeTable::parse(&file.text) {
        Ok(root) => root.into_inner(),
        Err(e) => {
            let syntax = ValueError {
                at: e.span().map_or(0, |span| span.start),
                what: e.message().to_string(),
                fix: "fix the TOML syntax".to_string(),
            };
            return (Vec::new(), vec![to_problem(&file.path, &file.text, syntax)]);
        }
    };
    let mut errors = unknown_keys(&root, &["check", "signed"]);
    let signed = read_field(&root, "signed", &mut errors, as_bool).unwrap_or(false);
    let mut checks = Vec::new();
    for item in check_items(&root, &mut errors) {
        let Some(table) = item.get_ref().as_table() else {
            errors.push(not_tables(item));
            continue;
        };
        match read_check(table, item.span().start, file, signed, in_repo) {
            Ok(check) => checks.push(check),
            Err(found) => errors.extend(found),
        }
    }
    let problems = errors.into_iter().map(|e| to_problem(&file.path, &file.text, e)).collect();
    (checks, problems)
}

/// The items of the top-level `check` array: none when the file has no `check`, and an error when it is not an
/// array. (`toml` does not say whether an array came from `[[check]]` headers or from `check = [...]`; an inline
/// array of tables reads the same.)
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
