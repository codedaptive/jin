//! Reads a check file value that must be a boolean.

use toml::de::DeValue;
use toml::Spanned;

use crate::value_error::ValueError;

/// The boolean `value` holds; anything else is an error at the value's start naming `field`.
pub(crate) fn as_bool(value: &Spanned<DeValue<'_>>, field: &str) -> Result<bool, ValueError> {
    value.get_ref().as_bool().ok_or_else(|| ValueError {
        at: value.span().start,
        what: format!("`{field}` is not true or false"),
        fix: format!("write {field} = true or {field} = false"),
    })
}

#[cfg(test)]
#[path = "as_bool_tests.rs"]
mod as_bool_tests;
