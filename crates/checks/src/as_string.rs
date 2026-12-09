//! Reads a check file value that must be a string.

use toml::de::DeValue;
use toml::Spanned;

use crate::value_error::ValueError;

/// The string `value` holds; anything else is an error at the value's start naming `field`.
pub(crate) fn as_string(value: &Spanned<DeValue<'_>>, field: &str) -> Result<String, ValueError> {
    value.get_ref().as_str().map(str::to_string).ok_or_else(|| ValueError {
        at: value.span().start,
        what: format!("`{field}` is not a string"),
        fix: format!("write {field} = \"...\""),
    })
}

#[cfg(test)]
#[path = "as_string_tests.rs"]
mod as_string_tests;
