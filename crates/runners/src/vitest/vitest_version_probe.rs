use std::ffi::OsString;

use procio::Cmd;

use super::vitest_probe_form::vitest_probe_form;

/// The program and arguments that ask `tool` its version for a run of `base`. vitest is asked through the program
/// the run starts, in the form `vitest_probe_form` gives, and None where it gives none (`vitest_probe_plan` records
/// that run's vitest `(unreadable)` before asking). Any other tool is asked `<tool> --version`. Jin's own environment
/// (`_inherited`) is not needed.
pub(crate) fn vitest_version_probe(
    tool: &str,
    base: &Cmd,
    _inherited: &dyn Fn(&str) -> Option<OsString>,
) -> Option<(OsString, Vec<OsString>)> {
    if tool == "vitest" {
        return vitest_probe_form(base);
    }
    Some((tool.into(), vec!["--version".into()]))
}
