//! Reads a check file value that must be a list of strings.

use toml::de::DeValue;
use toml::Spanned;

use crate::value_error::ValueError;

/// The strings of the list `value`, in order. A value that is not a list is an error at its start; an item that is
/// not a string is an error at that item.
pub(crate) fn as_strings(value: &Spanned<DeValue<'_>>, field: &str) -> Result<Vec<String>, ValueError> {
    let items = value.get_ref().as_array().ok_or_else(|| ValueError {
        at: value.span().start,
        what: format!("`{field}` is not a list of strings"),
        fix: format!("write {field} = [\"...\"]"),
    })?;
    items
        .iter()
        .map(|item| {
            item.get_ref().as_str().map(str::to_string).ok_or_else(|| ValueError {
                at: item.span().start,
                what: format!("an item of `{field}` is not a string"),
                fix: "write it in quotes".to_string(),
            })
        })
        .collect()
}

#[cfg(test)]
#[path = "as_strings_tests.rs"]
mod as_strings_tests;
