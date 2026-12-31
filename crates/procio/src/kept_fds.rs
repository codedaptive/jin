use std::ffi::{c_int, OsString};
use std::process::Command;

pub(crate) fn kept_fds(
    command: &Command,
    inherits_env: bool,
    inherited: impl Fn(&str) -> Option<OsString>,
    open: impl Fn(c_int) -> bool,
) -> Vec<c_int> {
    let mut kept = Vec::new();
    for name in ["MAKEFLAGS", "CARGO_MAKEFLAGS"] {
        let inherited_value;
        let flags = match command.get_envs().find(|&(key, _)| key == name) {
            Some((_, Some(value))) => Some(value),
            Some((_, None)) => None,
            None if inherits_env => {
                inherited_value = inherited(name);
                inherited_value.as_deref()
            }
            None => None,
        };
        if let Some(value) = flags {
            kept.extend(crate::jobserver_fds::jobserver_fds(value, &open));
        }
    }
    kept.sort_unstable();
    kept.dedup();
    kept
}
