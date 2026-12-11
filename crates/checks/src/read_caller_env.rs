//! Reads a check's `caller_env`: the variables the run takes from the caller's environment whose values key its
//! receipt (spec s4).

use std::collections::BTreeMap;

use toml::de::DeTable;

use super::run_token_name::RUN_TOKEN_NAME;
use super::scratch_home_names::SCRATCH_HOME_NAMES;
use crate::as_strings::as_strings;
use crate::value_error::ValueError;

pub(crate) fn read_caller_env(
    table: &DeTable<'_>,
    env: &BTreeMap<String, String>,
    errors: &mut Vec<ValueError>,
) -> Vec<String> {
    let Some(value) = table.get("caller_env") else {
        return Vec::new();
    };
    let names = match as_strings(value, "caller_env") {
        Ok(names) => names,
        Err(e) => {
            errors.push(e);
            return Vec::new();
        }
    };
    // as_strings succeeded, so the value is a list and each name is the item at the same place.
    let items = value.get_ref().as_array().into_iter().flatten();
    let mut kept = Vec::new();
    for (name, item) in names.into_iter().zip(items) {
        match refusal(&name, env) {
            None => kept.push(name),
            Some((what, fix)) => errors.push(ValueError { at: item.span().start, what, fix }),
        }
    }
    kept
}

fn refusal(name: &str, env: &BTreeMap<String, String>) -> Option<(String, String)> {
    if name.is_empty() {
        return Some((
            "an empty name in `caller_env`".to_string(),
            "write a variable name, or remove the empty entry".to_string(),
        ));
    }
    if name.contains('=') {
        return Some((
            format!("`{name}` in `caller_env` holds `=`"),
            "write the variable name only, without `=` or a value".to_string(),
        ));
    }
    if name.eq_ignore_ascii_case(RUN_TOKEN_NAME) {
        return Some((
            format!("`{name}` in `caller_env` is set by Jin for each run"),
            "remove it from caller_env".to_string(),
        ));
    }
    if SCRATCH_HOME_NAMES.iter().any(|home| home.eq_ignore_ascii_case(name)) {
        return Some((
            format!("`{name}` in `caller_env` is set by reproduce for its scratch home"),
            "name the variable that holds the folder the tests read, such as the model's own".to_string(),
        ));
    }
    let key = env.keys().find(|key| key.eq_ignore_ascii_case(name))?;
    Some((
        format!("`{name}` in `caller_env` is `{key}` in `env`"),
        "env already sets it; remove it from caller_env".to_string(),
    ))
}

#[cfg(test)]
#[path = "read_caller_env_tests.rs"]
mod read_caller_env_tests;
#[cfg(test)]
#[path = "read_caller_env_home_tests.rs"]
mod read_caller_env_home_tests;
