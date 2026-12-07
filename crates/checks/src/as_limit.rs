//! Reads a check's `limit` or `idle`: a time in seconds.

use toml::de::DeValue;
use toml::Spanned;

use crate::value_error::ValueError;

/// The seconds `value` names: a positive integer, or a string `<n>s`, `<n>m` or `<n>h` with `n` a positive integer.
/// Anything else, zero, or a time too large for `u64` seconds is an error at the value's start that names `field`.
pub(crate) fn as_limit(value: &Spanned<DeValue<'_>>, field: &str) -> Result<u64, ValueError> {
    let secs = match value.get_ref() {
        DeValue::Integer(i) => u64::from_str_radix(i.as_str(), i.radix()).ok(),
        DeValue::String(s) => from_text(s),
        _ => None,
    };
    secs.filter(|&n| n > 0).ok_or_else(|| ValueError {
        at: value.span().start,
        what: format!("{field} is not a time"),
        fix: "write seconds, or a time such as \"90s\", \"10m\" or \"2h\"".to_string(),
    })
}

/// `<n>s`, `<n>m` or `<n>h` in seconds; `n` is digits only, so a sign or a space is refused.
fn from_text(s: &str) -> Option<u64> {
    let unit = s.chars().last()?;
    let per_unit = match unit {
        's' => 1,
        'm' => 60,
        'h' => 3600,
        _ => return None,
    };
    let n = &s[..s.len() - unit.len_utf8()];
    if n.is_empty() || !n.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    n.parse::<u64>().ok()?.checked_mul(per_unit)
}

#[cfg(test)]
#[path = "as_limit_tests.rs"]
mod as_limit_tests;
