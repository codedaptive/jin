use std::ffi::OsString;

use procio::Cmd;

use super::vitest_probe_form::vitest_probe_form;

/// The program and arguments that ask `tool` its version for a run of `base`. vitest is asked through the program
/// the run starts, in the form `vitest_probe_form` gives, never a vitest found on PATH. A run it gives no form for is
/// never asked, since `vitest_probe_plan` records its vitest `(unreadable)`; for it this gives the run's own program
/// with `--version`. Any other tool is asked `<tool> --version`. Jin's own environment (`_inherited`) is not needed.
pub(crate) fn vitest_version_probe(
    tool: &str,
    base: &Cmd,
    _inherited: &dyn Fn(&str) -> Option<OsString>,
) -> (OsString, Vec<OsString>) {
    if tool != "vitest" {
        return (tool.into(), vec!["--version".into()]);
    }
    vitest_probe_form(base).unwrap_or_else(|| (base.program.clone(), vec!["--version".into()]))
}
