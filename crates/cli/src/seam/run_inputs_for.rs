//! run_inputs_for: what a run's receipt needs from this machine and the repository (spec s7 `code`, `platform`,
//! `machine`), read through ccvcslib and the receipts crate.
use crate::record::RunInputs;
use ccvcslib::{GitVcs, Vcs};
use receipts::{current_platform, host_name, machine_label, RunScope, ScrubContext};
use std::collections::BTreeMap;
use std::path::Path;

/// The machine's facts for a run in the repository whose top is `top`: the platform, the machine's label from its
/// host name (this build reads no configured label), the commit HEAD names (`None` before the first commit or when
/// git cannot say), whether the folder is clean (no tracked file differs from HEAD and no file is untracked; `None`
/// when git cannot say), and the scrub of `top`, the host name and the caller's environment values (all passed; the
/// scrub replaces those of 8 or more characters, and the values of USER, LOGNAME, HOME, USERNAME and USERPROFILE
/// whatever their length). The run's own facts are left for the caller to set: scope `Whole`, start 0, not sealed, no
/// tools, no earlier list, no receipts replaced, no numbers and an empty log.
pub(crate) fn run_inputs_for(top: &Path) -> RunInputs {
    let host = host_name();
    let vcs = GitVcs::default();
    RunInputs {
        scope: RunScope::Whole,
        started_ms: 0,
        platform: current_platform(),
        machine: machine_label(None, &host),
        tools: BTreeMap::new(),
        commit: vcs.revision(top).ok().map(|revision| revision.0),
        clean: match (vcs.tracked_changes(top), vcs.files(top)) {
            (Ok(changed), Ok(files)) => Some(!changed && files.untracked.is_empty()),
            _ => None,
        },
        sealed: false,
        earlier_list: None,
        replaces: Vec::new(),
        numbers: Vec::new(),
        log: Vec::new(),
        scrub: ScrubContext {
            repo_root: top.to_path_buf(),
            host_name: host,
            env_values: std::env::vars_os().filter_map(|(_, value)| value.into_string().ok()).collect(),
        },
    }
}
