//! `cargo_version_probe`: how a cargo check's tools are asked their versions.
//!
//! No sibling unit tests: it hands `version_probe` the inherited `RUSTC`; `run/version_probe_tests.rs` proves
//! `version_probe` and `tests/run_check/tool_versions.rs` runs it through `tool_versions`.

use std::ffi::OsString;

use procio::Cmd;

use crate::run::version_probe;

/// The program and arguments that ask `tool` its version for a run of `base`, with Jin's own `RUSTC`, read
/// through `inherited`, as the fallback rustc.
pub(crate) fn cargo_version_probe(
    tool: &str,
    base: &Cmd,
    inherited: &dyn Fn(&str) -> Option<OsString>,
) -> Option<(OsString, Vec<OsString>)> {
    Some(version_probe(tool, base, inherited("RUSTC")))
}
