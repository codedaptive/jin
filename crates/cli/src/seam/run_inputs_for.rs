use super::this_machine::this_machine;
use crate::record::RunInputs;
use ccvcslib::{GitVcs, Vcs};
use receipts::{current_platform, host_name, LogPart, RunScope, ScrubContext, TimeAnswer};
use std::collections::BTreeMap;
use std::path::Path;

pub(crate) fn run_inputs_for(top: &Path) -> RunInputs {
    let host = host_name();
    let vcs = GitVcs::default();
    RunInputs {
        scope: RunScope::Whole,
        started_ms: 0,
        platform: current_platform(),
        machine: this_machine(&host),
        tools: BTreeMap::new(),
        commit: vcs.revision(top).ok().map(|revision| revision.0),
        clean: runners::folder_clean(top).ok(),
        sealed: false,
        earlier_list: None,
        replaces: Vec::new(),
        settles: Vec::new(),
        numbers: Vec::new(),
        log: LogPart::default(),
        build: TimeAnswer::NotObserved,
        outside: Vec::new(),
        caller_env: BTreeMap::new(),
        scrub: ScrubContext {
            repo_root: top.to_path_buf(),
            host_name: host,
            env_values: std::env::vars_os().filter_map(|(_, value)| value.into_string().ok()).collect(),
        },
    }
}
