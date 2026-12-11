use std::ffi::OsString;
use std::path::PathBuf;

use procio::Cmd;

use super::vitest_probe_form::vitest_probe_form;
use super::yarn_bin_folders::yarn_bin_folders;

/// The program and arguments that ask `tool` its version for a run of `base`. vitest is asked through the program
/// the run starts (on Windows a yarn run's is the bin `yarn_vitest` finds), in the form `vitest_probe_form` gives, and
/// None where it gives none (`vitest_probe_plan` records that run's vitest `(unreadable)` before asking; one that
/// gets None here is recorded the same way). Any other tool is asked `<tool> --version`. Jin's own
/// environment (`_inherited`) is not needed.
pub(crate) fn vitest_version_probe(
    tool: &str,
    base: &Cmd,
    _inherited: &dyn Fn(&str) -> Option<OsString>,
) -> Option<(OsString, Vec<OsString>)> {
    if tool == "vitest" {
        return vitest_probe_form(base, cfg!(windows), &|| yarn_vitest(base));
    }
    Some((tool.into(), vec!["--version".into()]))
}

/// For a run of `base`, the first `vitest` found under PATHEXT in the bin folders yarn puts first (`yarn_bin_folders`,
/// reading package.json and yarn.json files from disk), never on the process PATH.
/// None when the run has no cwd, no folder holds one, or the folders cannot be joined into a PATH.
fn yarn_vitest(base: &Cmd) -> Option<PathBuf> {
    let folders = yarn_bin_folders(base.cwd.as_deref()?, &|path| std::fs::read_to_string(path).ok());
    procio::which_for(&Cmd { env: vec![("PATH".into(), std::env::join_paths(folders).ok()?)], ..Cmd::new("vitest") })
}
