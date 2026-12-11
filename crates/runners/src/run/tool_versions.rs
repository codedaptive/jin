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

/// Tool name to version for `check`'s run (spec s7, the receipt's `tools`), as the check's runner says (s10 duty 3); a
/// tool with a `tool_form` row (go) is asked its row's way whatever the runner, and a runner with no `version_probe`
/// asks any other tool `<tool> --version`. A cargo check records `cargo` and `rustc`, a swift check `swift`, and every
/// check its declared `tools`, each asked its version from the folder and with the check's `env` the check runs with
/// (the check file's folder under `root`, as given), so a rust-toolchain file there is honoured. A sealed run's
/// versions come from `run_check_and_versions` and `run_measure_and_versions`, which ask them inside the copy. For a
/// cargo check a leading `+<toolchain>` selector of the check's command is kept for `cargo` and `rustc` only when the
/// command starts cargo itself; a command that does not (a script, a shell) has `cargo` asked `cargo --version` and
/// `rustc` asked `rustc --version`, with no selector, looked up on the check's `PATH` in its folder, so they answer
/// for the toolchain the check uses; an explicit `RUSTC` path (the check's, else the inherited one) is asked without
/// it. A tool the runner records, or the check declares, that cannot be run or read is recorded as `(unreadable)`.
/// It never runs the check, and neither it nor a run asks a pytest through a launcher that could make an environment
/// (the runner's `probe_plan`, reading the files under `root`): a pytest a launcher starts is not asked and not
/// recorded, declared or not, only in the exact `<launcher> run pytest` shape whose root lock names pytest (`poetry
/// run pytest` with a `poetry.lock` naming it; pytest/mod.rs gives the shapes); is asked through `env` and `python`
/// launchers (`env CI=1 pytest --version`); and is recorded `(unreadable)` unasked otherwise (hatch, `uvx`, `uv tool
/// run`, a project option, an unlocked pytest). Status and the run read the same plan, so they give the same map and
/// a receipt matches here. vitest is asked in the form `vitest_probe_form` gives (through yarn, bun or node, say;
/// `vitest_version_probe`; on Windows a yarn run's is the first `vitest` found under PATHEXT in the bin folders yarn
/// puts first, found by reading package.json and yarn.json files from disk): it runs an installed binary with no
/// install and no script. A vitest run with no such form is recorded `(unreadable)` unasked, and so is a Windows yarn
/// run whose probe finds no such bin.
pub fn tool_versions(check: &Check, root: &Path) -> BTreeMap<String, String> {
    versions_for(check, &run_command(check, root, &[]))
}
