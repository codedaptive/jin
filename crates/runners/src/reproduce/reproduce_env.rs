//! `reproduce_env`: the inherited variables a reproduced run keeps (spec s14).

use std::ffi::OsString;

/// The variables a reproduced check keeps from Tensile's environment, all others gone: orchestrate's allowlist
/// (`scripts/measurements.ts`). An allowlist rather than a list to remove, so a variable nobody thought of (a token,
/// a tool's own setting) cannot change the run or leak into it; these few are what a program needs to be found,
/// print text and know the time zone and its user. `HOME`, the `XDG_*` homes and `TMPDIR` are not on it: procio's
/// scratch home sets them to a new empty folder.
pub(crate) fn reproduce_env() -> Vec<OsString> {
    ["PATH", "LANG", "LC_ALL", "LC_CTYPE", "TZ", "TERM", "USER", "LOGNAME", "SHELL"].map(OsString::from).to_vec()
}
