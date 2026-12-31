use super::caller_home;
use std::ffi::{OsStr, OsString};
use std::sync::OnceLock;

static CALL_HOME: OnceLock<Option<OsString>> = OnceLock::new();

pub(crate) fn call_home() -> Option<&'static OsStr> {
    CALL_HOME.get_or_init(|| caller_home(&|name| std::env::var_os(name), cfg!(windows))).as_deref()
}
