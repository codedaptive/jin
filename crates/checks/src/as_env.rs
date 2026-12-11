//! Reads a check's `env`: a table of variable names to string values.

use std::collections::BTreeMap;

use toml::de::DeValue;
use toml::Spanned;

use crate::read_check::run_token_name::RUN_TOKEN_NAME;
use crate::value_error::ValueError;

pub(crate) fn as_env(value: &Spanned<DeValue<'_>>, field: &str) -> Result<BTreeMap<String, String>, ValueError> {
    let table = value.get_ref().as_table().ok_or_else(|| ValueError {
        at: value.span().start,
        what: format!("`{field}` is not a table"),
        fix: format!("write {field} = {{ NAME = \"value\" }}"),
    })?;
    table
        .iter()
        .map(|(name, v)| {
            if name.get_ref().eq_ignore_ascii_case(RUN_TOKEN_NAME) {
                return Err(ValueError {
                    at: name.span().start,
                    what: format!("`{}` in `{field}` is set by Jin for each run", name.get_ref()),
                    fix: format!("remove it from {field}"),
                });
            }
            match v.get_ref().as_str() {
                Some(s) => Ok((name.get_ref().to_string(), s.to_string())),
                None => Err(ValueError {
                    at: v.span().start,
                    what: format!("the value of `{}` in `{field}` is not a string", name.get_ref()),
                    fix: "write it in quotes".to_string(),
                }),
            }
        })
        .collect()
}

#[cfg(test)]
#[path = "as_env_tests.rs"]
mod as_env_tests;
