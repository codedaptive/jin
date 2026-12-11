use receipts::caller_env_hash;
use std::collections::BTreeMap;
use std::ffi::OsString;

pub(crate) fn caller_env_now(
    names: &[String],
    read: impl Fn(&str) -> Option<OsString>,
) -> BTreeMap<String, Option<String>> {
    names
        .iter()
        .map(|name| (name.clone(), caller_env_hash(read(name).as_deref().map(|value| value.as_encoded_bytes()))))
        .collect()
}
