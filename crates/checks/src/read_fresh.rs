//! Reads a check's `fresh`: whether it is always run, never answered from a receipt (spec s4, s15).

use toml::de::DeTable;

use crate::as_bool::as_bool;
use crate::value_error::ValueError;
use crate::Kind;

/// The `fresh` of `table` for a check of `kind`. When the file does not say: `Some(true)` for a measure, which is
/// always run fresh (s15), else `None`. A value that is not a boolean is the `as_bool` error; `fresh = false` on a
/// measure is an error at the value, since a measure is never answered from a receipt.
pub(crate) fn read_fresh(table: &DeTable<'_>, kind: Kind, errors: &mut Vec<ValueError>) -> Option<bool> {
    let Some(value) = table.get("fresh") else {
        return (kind == Kind::Measure).then_some(true);
    };
    let fresh = match as_bool(value, "fresh") {
        Ok(fresh) => fresh,
        Err(e) => {
            errors.push(e);
            return None;
        }
    };
    if !fresh && kind == Kind::Measure {
        errors.push(ValueError {
            at: value.span().start,
            what: "a measure is always run fresh; `fresh = false` is not allowed".to_string(),
            fix: "remove fresh = false".to_string(),
        });
    }
    Some(fresh)
}

#[cfg(test)]
#[path = "read_fresh_tests.rs"]
mod read_fresh_tests;
