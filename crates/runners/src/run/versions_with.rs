//! `versions_with`: a check's tool versions, each asked through the caller's `ask`.
//!
//! Pure given its two closures, so its sibling tests prove it.

use std::collections::BTreeMap;
use std::ffi::{OsStr, OsString};

use checks::Check;
use procio::Cmd;

use super::reader_for::reader_for;
use super::tool_form::tool_form;
use super::versions_from::versions_from;

/// What asks a program its version: given the run's command, the program and its arguments, what it printed.
type Ask<'a> = dyn Fn(&Cmd, &OsStr, &[OsString]) -> Option<String> + 'a;

/// Tool name to version for `check`'s run (spec s7), each tool asked by `ask` given `base`, the program and its
/// arguments: a tool with a `tool_form` row gets them from that row's probe, whichever runner the check uses; any
/// other tool from the check's runner's `version_probe`, reading Jin's environment through `inherited`, or, with
/// no runner or no `version_probe`, they are `<tool> --version`. With `starts_launchers` false, a tool whose runner
/// probe would start a launcher (the runner's `probe_starts_launcher` holds for the tool and `base`) is not asked
/// and reads as if it could not be run. `ask` gives what the program printed, or None when it could not be run or
/// read. A runner's tool that cannot be run or read is left out; a declared one is recorded as `(unreadable)`.
pub(crate) fn versions_with(
    check: &Check,
    base: &Cmd,
    inherited: &dyn Fn(&str) -> Option<OsString>,
    ask: &Ask<'_>,
    starts_launchers: bool,
) -> BTreeMap<String, String> {
    let runner = reader_for(check).ok().and_then(|reader| reader.runner());
    let probe = runner.and_then(|runner| Some((runner.version_probe?, runner.probe_starts_launcher)));
    versions_from(check, &|tool| {
        let (program, args) = match (tool_form(tool), probe) {
            (Some((form_probe, _)), _) => form_probe(tool, base, inherited),
            (None, Some((_, Some(starts)))) if !starts_launchers && starts(tool, base) => return None,
            (None, Some((probe, _))) => probe(tool, base, inherited),
            (None, None) => (tool.into(), vec!["--version".into()]),
        };
        ask(base, &program, &args)
    })
}
