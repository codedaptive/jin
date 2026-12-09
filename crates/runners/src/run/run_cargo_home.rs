//! `run_cargo_home`: the cargo home an ordinary run of a check uses.
//!
//! Pure: the caller gives the environment to read. Sibling unit tests in `run_cargo_home_tests.rs`.

use std::ffi::OsString;
use std::path::PathBuf;

use checks::Check;

/// The cargo home a run of `check` uses, reading the inherited environment through `var`: the check's own `env`
/// `CARGO_HOME` when set, since it wins in the run (`run_command`); else the inherited `CARGO_HOME`, since the run
/// inherits Jin's environment; else `.cargo` under `HOME`, else under `USERPROFILE`; `None` when none of
/// `CARGO_HOME`, `HOME` and `USERPROFILE` is set in Jin's environment, so the run names no home and never a relative
/// `.cargo`. An empty value counts as unset.
pub(crate) fn run_cargo_home(check: &Check, var: &dyn Fn(&str) -> Option<OsString>) -> Option<OsString> {
    let set = |value: Option<OsString>| value.filter(|value| !value.is_empty());
    set(check.env.get("CARGO_HOME").map(OsString::from))
        .or_else(|| set(var("CARGO_HOME")))
        .or_else(|| {
            let home = set(var("HOME")).or_else(|| set(var("USERPROFILE")))?;
            Some(PathBuf::from(home).join(".cargo").into_os_string())
        })
}
