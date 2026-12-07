//! Reads a check's `kind`.

use toml::de::DeValue;
use toml::Spanned;

use crate::as_string::as_string;
use crate::value_error::ValueError;
use crate::Kind;

/// The kind `value` names; a word other than the five kinds is an error at the value's start listing them.
pub(crate) fn read_kind(value: &Spanned<DeValue<'_>>, field: &str) -> Result<Kind, ValueError> {
    match as_string(value, field)?.as_str() {
        "test" => Ok(Kind::Test),
        "command" => Ok(Kind::Command),
        "drive" => Ok(Kind::Drive),
        "measure" => Ok(Kind::Measure),
        "model" => Ok(Kind::Model),
        other => Err(ValueError {
            at: value.span().start,
            what: format!("unknown kind `{other}`"),
            fix: "use one of: test, command, drive, measure, model".to_string(),
        }),
    }
}

#[cfg(test)]
#[path = "read_kind_tests.rs"]
mod read_kind_tests;
