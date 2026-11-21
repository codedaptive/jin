//! `tool_versions`: the tools a check's run uses and their versions.
//!
//! It starts programs, so it has no unit tests; which tools it asks for and how it reads them are `versions_from`'s,
//! and which program and arguments ask each one are `version_probe`'s, both tested there.
//! tests/run_check/tool_versions.rs proves it.

use std::collections::BTreeMap;
use std::path::Path;

use checks::Check;

use super::run_command::run_command;
use super::version_output::version_output;
use super::version_probe::version_probe;
use super::versions_from::versions_from;

/// Tool name to version for `check`'s run (spec s7, the receipt's `tools`). Only a cargo check records tools for
/// now: `cargo` and `rustc`, each asked its version from the folder and with the check's `env` the check runs with
/// (the check file's folder under `root`, the repository top or a sealed copy's root), so a rust-toolchain file there
/// is honoured. A leading `+<toolchain>` selector of the check's command is kept for both, so they answer for the
/// toolchain the check uses; an explicit `RUSTC` path (the check's, else the inherited one) is asked without it. A
/// tool that cannot be run or read is left out. It never runs the check.
pub fn tool_versions(check: &Check, root: &Path) -> BTreeMap<String, String> {
    let base = run_command(check, root, &[]);
    versions_from(check, &|tool| {
        let (program, args) = version_probe(tool, &base, std::env::var_os("RUSTC"));
        version_output(&base, &program, &args)
    })
}
