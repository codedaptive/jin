//! Finds the keys of a table that the check file does not know.

use toml::de::DeTable;

use crate::value_error::ValueError;

/// One error per key of `table` not in `allowed`, at the key, with the allowed keys as the fix.
pub(crate) fn unknown_keys(table: &DeTable<'_>, allowed: &[&str]) -> Vec<ValueError> {
    table
        .keys()
        .filter(|key| !allowed.contains(&key.get_ref().as_ref()))
        .map(|key| ValueError {
            at: key.span().start,
            what: format!("unknown field `{}`", key.get_ref()),
            fix: format!("remove it, or use one of: {}", allowed.join(", ")),
        })
        .collect()
}

#[cfg(test)]
#[path = "unknown_keys_tests.rs"]
mod unknown_keys_tests;
