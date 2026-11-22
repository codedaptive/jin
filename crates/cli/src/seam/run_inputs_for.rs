//! run_inputs_for: what a run's receipt needs from this machine and the repository (spec s7 `code`, `platform`,
//! `tools`, `machine`), read through procio and the receipts and runners crates.
use crate::record::RunInputs;
use checks::Check;
use receipts::{current_platform, host_name, machine_label, RunScope, ScrubContext};
use std::path::Path;

/// The machine's facts for a run of `check` in the repository whose top is `top`: the platform, the machine's label
/// from its host name (this build reads no configured label), the runners crate's versions of the check's tools,
/// read from the check's folder under `top`, the commit HEAD names (`None` before the first commit or when git
/// cannot say), whether the folder is clean (no tracked file differs from HEAD and no file is untracked; `None` when
/// git cannot say), and the scrub of `top`, the host name and the caller's environment values (all passed; the scrub
/// replaces those of 8 or more characters, and the values of USER, LOGNAME and HOME whatever their length). The
/// run's own facts are left for the caller to set: scope `Whole`, start 0, not sealed, no earlier list, no receipts
/// replaced, no numbers and an empty log.
///
/// The tools are read under `top` for a sealed run too: runners makes the sealed copy inside the run `run_measure`
/// starts and removes it before returning, and the copy holds every entry git sees in `top` (tracked or untracked,
/// not ignored), so the same toolchain file answers. The one gap is a git-ignored toolchain file, which `top` sees
/// and the copy lacks.
pub(crate) fn run_inputs_for(top: &Path, check: &Check) -> RunInputs {
    let host = host_name();
    RunInputs {
        scope: RunScope::Whole,
        started_ms: 0,
        platform: current_platform(),
        machine: machine_label(None, &host),
        tools: runners::tool_versions(check, top),
        commit: procio::rev_parse(top, "HEAD").ok().flatten().map(|oid| oid.as_str().to_string()),
        clean: match (procio::changed_files(top, "HEAD"), procio::untracked_files(top)) {
            (Ok(changed), Ok(untracked)) => Some(changed.is_empty() && untracked.is_empty()),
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
