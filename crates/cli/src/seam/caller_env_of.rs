use super::caller_env_now::caller_env_now;
use std::collections::BTreeMap;

pub(crate) fn caller_env_of(check: &checks::Check) -> BTreeMap<String, Option<String>> {
    caller_env_now(&check.caller_env, |name| std::env::var_os(name))
}
