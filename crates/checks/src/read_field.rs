//! Reads one optional field of a table, keeping its error with the others of the table.

use toml::de::{DeTable, DeValue};
use toml::Spanned;

use crate::value_error::ValueError;

/// The field `name` of `table` read by `read`: `None` when the field is absent, or when `read` refuses it, in which
/// case its error is pushed onto `errors` so a table reports every problem, not the first only.
pub(crate) fn read_field<T>(
    table: &DeTable<'_>,
    name: &str,
    errors: &mut Vec<ValueError>,
    read: impl FnOnce(&Spanned<DeValue<'_>>, &str) -> Result<T, ValueError>,
) -> Option<T> {
    match read(table.get(name)?, name) {
        Ok(v) => Some(v),
        Err(e) => {
            errors.push(e);
            None
        }
    }
}

#[cfg(test)]
#[path = "read_field_tests.rs"]
mod read_field_tests;
