//! `versions_with`: a check's tool versions, each asked through the caller's `ask`.
//!
//! Pure given its three closures, so its sibling tests prove it.

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use std::ffi::{OsStr, OsString};
use std::path::{Component, Path, PathBuf};

use checks::Check;
use procio::Cmd;

use super::reader_for::reader_for;
use super::tool_form::tool_form;
use super::versions_from::versions_from;
use crate::runner::ProbePlan;

/// What asks a program its version: given the run's command, the program and its arguments, what it printed.
type Ask<'a> = dyn Fn(&Cmd, &OsStr, &[OsString]) -> Option<String> + 'a;

/// Tool name to version for `check`'s run (spec s7), each tool asked by `ask` given `base`, the program and its
/// arguments: a tool with a `tool_form` row gets them from that row's probe, whichever runner the check uses. Any
/// other tool is first given to the check's runner's `probe_plan`, with a reader of files named relative to the
/// repository root (`base`'s folder less the check file's own folder, read through `read`; a `base` with no folder
/// reads nothing): `Pinned` (a lock names the pytest a launcher starts) is never asked and is left out of the map,
/// declared or not; `Unreadable` is never asked and is `(unreadable)`; `Ask`, or a runner with no `probe_plan`, is
/// asked through the runner's `version_probe`, reading Jin's environment through `inherited`, or, with no runner or
/// no `version_probe`, `<tool> --version`; a probe that gives no form leaves the tool `(unreadable)`. The run and
/// status call this with the same `base` and reader, so they give the same map. `ask` gives what the program printed,
/// or None when it could not be run or read. Any other tool the runner records, or the check declares, that cannot be
/// run or read is `(unreadable)`.
pub(crate) fn versions_with(
    check: &Check,
    base: &Cmd,
    inherited: &dyn Fn(&str) -> Option<OsString>,
    ask: &Ask<'_>,
    read: &dyn Fn(&Path) -> Option<String>,
) -> BTreeMap<String, String> {
    let runner = reader_for(check).ok().and_then(|reader| reader.runner());
    let probe = runner.and_then(|runner| runner.version_probe);
    let plan = runner.and_then(|runner| runner.probe_plan);
    let root = repository_root(check, base);
    let read_root_file = |name: &str| read(&root.as_ref()?.join(name));
    let not_asked = RefCell::new(BTreeSet::new());
    let mut versions = versions_from(check, &|tool| {
        let (program, args) = match tool_form(tool) {
            Some((form_probe, _)) => form_probe(tool, base, inherited)?,
            None => match plan.map_or(ProbePlan::Ask, |plan| plan(tool, base, &read_root_file)) {
                ProbePlan::Pinned => {
                    not_asked.borrow_mut().insert(tool.to_owned());
                    return None;
                }
                ProbePlan::Unreadable => return None,
                ProbePlan::Ask => match probe {
                    Some(probe) => probe(tool, base, inherited)?,
                    None => (tool.into(), vec!["--version".into()]),
                },
            },
        };
        ask(base, &program, &args)
    });
    let not_asked = not_asked.into_inner();
    versions.retain(|tool, _| !not_asked.contains(tool));
    versions
}

/// The repository root for a run of `check` from `base`'s folder, which `run_command` makes the check file's folder
/// under the root: that folder with as many trailing folders dropped as the check file's own folder has. None when
/// `base` has no folder or is shallower than that.
fn repository_root(check: &Check, base: &Cmd) -> Option<PathBuf> {
    let depth = Path::new(&check.file)
        .parent()
        .map_or(0, |parent| parent.components().filter(|part| matches!(part, Component::Normal(_))).count());
    base.cwd.as_deref()?.ancestors().nth(depth).map(Path::to_path_buf)
}
