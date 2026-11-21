//! run_inputs_for: what a run's receipt needs from this machine and the repository (spec s7 `code`, `platform`,
//! `tools`, `machine`), read through procio and the receipts crate.
use super::tool_versions::tool_versions;
use crate::record::RunInputs;
use checks::Check;
use receipts::{current_platform, host_name, machine_label, RunScope, ScrubContext};
use std::path::Path;
use std::time::Duration;

/// How long `<tool> --version` may take before tn records no version for it.
const VERSION_LIMIT: Duration = Duration::from_secs(10);

/// The machine's facts for a run of `check` in the repository whose top is `top`: the platform, the machine's label
/// from its host name (this build reads no configured label), the runner's tool versions, the commit HEAD names
/// (`None` before the first commit or when git cannot say), whether the folder is clean (no tracked file differs
/// from HEAD and no file is untracked; `None` when git cannot say), and the scrub of `top`, the host name and every
/// value in the caller's environment. The run's own facts are left for the caller to set: scope `Whole`, start 0,
/// not sealed, no earlier list and an empty log.
pub(crate) fn run_inputs_for(top: &Path, check: &Check) -> RunInputs {
    let host = host_name();
    RunInputs {
        scope: RunScope::Whole,
        started_ms: 0,
        platform: current_platform(),
        machine: machine_label(None, &host),
        tools: tool_versions(check, &version_output),
        commit: procio::rev_parse(top, "HEAD").ok().flatten().map(|oid| oid.as_str().to_string()),
        clean: match (procio::changed_files(top, "HEAD"), procio::untracked_files(top)) {
            (Ok(changed), Ok(untracked)) => Some(changed.is_empty() && untracked.is_empty()),
            _ => None,
        },
        sealed: false,
        earlier_list: None,
        log: Vec::new(),
        scrub: ScrubContext {
            repo_root: top.to_path_buf(),
            host_name: host,
            env_values: std::env::vars_os().filter_map(|(_, value)| value.into_string().ok()).collect(),
        },
    }
}

/// What `tool --version` printed on stdout, when it ran and exited 0.
fn version_output(tool: &str) -> Option<String> {
    let cmd = procio::Cmd { args: vec!["--version".into()], timeout: Some(VERSION_LIMIT), ..procio::Cmd::new(tool) };
    procio::run(&cmd)
        .ok()
        .filter(|output| output.code == Some(0))
        .map(|output| String::from_utf8_lossy(&output.stdout).into_owned())
}
