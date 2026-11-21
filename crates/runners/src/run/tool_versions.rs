//! `tool_versions`: the tools a check's run uses and their versions.
//!
//! It starts programs, so it has no unit tests; which tools it asks for and how it reads them are `versions_from`'s,
//! tested there. tests/run_check/tool_versions.rs proves it.

use std::collections::BTreeMap;
use std::ffi::OsString;
use std::path::Path;

use checks::Check;
use procio::Cmd;

use super::run_command::run_command;
use super::version_output::version_output;
use super::versions_from::versions_from;

/// Tool name to version for `check`'s run (spec s7, the receipt's `tools`). Only a cargo check records tools for
/// now: `cargo` and `rustc`, each asked with `--version` from the folder and with the check's `env` the check runs
/// with (the check file's folder under `root`, the repository top or a sealed copy's root), so a rust-toolchain file
/// there is honoured. A tool that cannot be run or read is left out. It never runs the check.
pub fn tool_versions(check: &Check, root: &Path) -> BTreeMap<String, String> {
    let base = run_command(check, root, &[]);
    versions_from(check, &|tool| version_output(&base, &program_for(tool, &base)))
}

/// The program asked for `tool`: for `cargo`, the program the check starts (a relative path already joined to its
/// folder); for `rustc`, the check's `RUSTC` (the last one set), else the inherited `RUSTC`, else `rustc`; any other
/// name as itself.
fn program_for(tool: &str, base: &Cmd) -> OsString {
    match tool {
        "cargo" => base.program.clone(),
        "rustc" => base
            .env
            .iter()
            .rev()
            .find(|(name, _)| name == "RUSTC")
            .map(|(_, value)| value.clone())
            .or_else(|| std::env::var_os("RUSTC"))
            .unwrap_or_else(|| "rustc".into()),
        other => other.into(),
    }
}
