//! run_inputs_for: what a run's receipt needs from this machine and the repository (spec s7 `code`, `platform`,
//! `machine`), read through ccvcslib and the runners and receipts crates.
use crate::record::RunInputs;
use ccvcslib::{GitVcs, Vcs};
use receipts::{current_platform, host_name, machine_label, RunScope, ScrubContext};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// The machine's facts for a run in the repository whose top is `top`: the platform, the machine's label from its
/// host name (this build reads no configured label), the commit HEAD names (`None` before the first commit or when
/// git cannot say), whether the folder is clean (no edit of its own against the commit, where a path its sparse
/// patterns leave out is not an edit; `None` when it cannot be told), and the scrub of `top`, the host name and the
/// caller's environment values (all passed; the scrub replaces those of 8 or more characters, and the values of USER,
/// LOGNAME, HOME, USERNAME and USERPROFILE whatever their length). The run's own facts are left for the caller to
/// set: scope `Whole`, start 0, not sealed, no tools, no earlier list, no receipts replaced, none settled, no numbers
/// and no log path (an empty `PathBuf`).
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
        clean: runners::folder_clean(top).ok(),
        sealed: false,
        earlier_list: None,
        replaces: Vec::new(),
        settles: Vec::new(),
        numbers: Vec::new(),
        log: PathBuf::new(),
        scrub: ScrubContext {
            repo_root: top.to_path_buf(),
            host_name: host,
            env_values: std::env::vars_os().filter_map(|(_, value)| value.into_string().ok()).collect(),
        },
    }
}
