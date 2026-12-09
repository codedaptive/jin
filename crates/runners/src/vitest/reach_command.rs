use super::is_js_launcher::is_js_launcher;
use crate::run::tool_at;
use std::path::Path;

/// The check's `run` words narrowed to the test files Tessera named (s13 `--reach`): `run` with the files appended as
/// vitest's positional file filters, in the order given. None when no file is given, the run does not start vitest
/// (`tool_at` with `is_js_launcher`, as `failed_command`: under `make test` or `npm test` the files would not reach
/// vitest), or `run` has any `--` word: after vitest's own words the files would be passed through rather than read
/// as filters, and a `--` ending a launcher's options (`npm exec -- vitest run`) is not told apart from that one.
/// vitest runs a file whose path holds any filter, so a run that already names filters keeps them and may hold more
/// than the set, never less. `_folder` and `_at_top` are not used by this runner.
pub(crate) fn reach_command(run: &[String], files: &[String], _folder: &Path, _at_top: bool) -> Option<Vec<String>> {
    if files.is_empty() || run.iter().any(|word| word == "--") || tool_at(run, "vitest", is_js_launcher).is_none() {
        return None;
    }
    Some(run.iter().chain(files).cloned().collect())
}
