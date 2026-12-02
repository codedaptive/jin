//! `tool_versions`: the tools a check's run uses and their versions, asked under a given root.
//!
//! No unit tests: it is `versions_for` given the check's command under `root`, and that starts programs.
//! tests/run_check/tool_versions.rs proves it, and tests/launchers/pytest_project.rs for a pytest check run through a
//! launcher.

use std::collections::BTreeMap;
use std::path::Path;

use checks::Check;

use super::run_command::run_command;
use super::versions_for::versions_for;

/// Tool name to version for `check`'s run (spec s7, the receipt's `tools`), as the check's runner says (s10 duty
/// 2); a tool with a `tool_form` row (go) is asked its row's way whatever the runner, and a runner with no
/// `version_probe` asks any other tool `<tool> --version`. A cargo check records `cargo` and `rustc`, a swift
/// check `swift`, and every check its declared `tools`, each asked its version from the folder and with the check's
/// `env` the check runs with (the check file's folder under `root`, as given), so a rust-toolchain file there is
/// honoured. A sealed run's versions come from `run_check_and_versions` and `run_measure_and_versions`, which ask them inside the copy. For a
/// cargo check a leading `+<toolchain>` selector of the check's command is kept for both tools, so they answer for
/// the toolchain the check uses; an explicit `RUSTC` path (the check's, else the inherited one) is asked without it.
/// A runner's tool that cannot be run or read is left out; a declared one is recorded as `(unreadable)`.
/// It never runs the check, and it starts no pytest launcher (the runner's `probe_starts_launcher`): a pytest check
/// run through one (`poetry run pytest`, asked `poetry run pytest --version` on a run) is not asked, so pytest is
/// left out, or `(unreadable)` when declared, and a receipt that recorded it does not match. vitest's probe through
/// yarn or bun (`vitest_version_probe`) is still asked: it runs an installed binary with no install and no script.
pub fn tool_versions(check: &Check, root: &Path) -> BTreeMap<String, String> {
    versions_for(check, &run_command(check, root, &[]), false)
}
