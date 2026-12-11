//! Reads a check's `id`, which names its folder of receipts.

use toml::de::DeValue;
use toml::Spanned;

use crate::as_string::as_string;
use crate::value_error::ValueError;

/// The id `value` holds: ASCII letters, digits, `.`, `_` and `-`, not empty and starting with neither `.` nor `-`, so
/// it is always one plain folder name (never `.`, `..` or a hidden folder) and is never read as an option on the
/// command line.
pub(crate) fn read_id(value: &Spanned<DeValue<'_>>, field: &str) -> Result<String, ValueError> {
    let id = as_string(value, field)?;
    let allowed = |c: char| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-');
    if id.is_empty() || id.starts_with('.') || !id.chars().all(allowed) {
        return Err(ValueError {
            at: value.span().start,
            what: "the id is not a folder name".to_string(),
            fix: "use letters, digits, '.', '_' and '-'".to_string(),
        });
    }
    if id.starts_with('-') {
        return Err(ValueError {
            at: value.span().start,
            what: "the id starts with '-'".to_string(),
            fix: "rename it".to_string(),
        });
    }
    Ok(id)
}

#[cfg(test)]
#[path = "read_id_tests.rs"]
mod read_id_tests;
