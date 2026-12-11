//! `versions_for`: a check's tool versions, asked in a given command's folder and environment.
//!
//! It starts programs, so it has no unit tests; which tools it asks and how is `versions_with`'s, and the command
//! each probe runs is `probe_cmd`'s, both tested there. tests/run_check proves it.

use std::collections::BTreeMap;

use checks::Check;

use super::version_output::version_output;
use super::versions_with::versions_with;

/// Tool name to version for `check`'s run (spec s7), as `versions_with` gives it, each tool asked by `version_output`
/// from `base`'s folder and with `base`'s environment on top of Jin's own, which the runner's `version_probe`
/// also reads; a tool with a `tool_form` row (go) is asked its row's way whatever the runner. The runner's
/// `probe_plan` reads the repository's files from disk under the root `base`'s folder is in (on Windows a
/// yarn run's vitest probe also reads package.json and yarn.json files, above the root too), so a lock that names a
/// launcher's pytest leaves it unasked and unrecorded, and a launcher it cannot ask records it `(unreadable)`, as
/// `versions_with` says; any other tool the runner records, or the check declares, that cannot be run or read is
/// `(unreadable)`.
pub(crate) fn versions_for(check: &Check, base: &procio::Cmd) -> BTreeMap<String, String> {
    versions_with(check, base, &|name| std::env::var_os(name), &version_output, &|path| {
        std::fs::read_to_string(path).ok()
    })
}
