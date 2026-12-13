use super::broken_phrases::BROKEN_PHRASES;
use super::go_read::go_read;
use super::go_version_probe::go_version_probe;
use super::go_versions::go_versions;
use super::named_command::named_command;
use super::pinning_files::pinning_files;
use super::reach_command::reach_command;
use super::reach_unplaced::reach_unplaced;
use super::read_times::read_times;
use crate::runner::CANNOT_NAME;
use crate::runner::Runner;

pub(crate) const RUNNER: Runner = Runner {
    name: "go",
    pinning_files: pinning_files(),
    tools: &["go"],
    versions: Some(go_versions),
    version_probe: Some(go_version_probe),
    probe_plan: None,
    read_run: Some(go_read),
    broken_phrases: BROKEN_PHRASES,
    results_file: false,
    named_command: Some(named_command),
    reach_command: Some(|run, files, folder, at_top| {
        reach_command(run, files, folder, at_top).ok_or_else(|| CANNOT_NAME.to_string())
    }),
    reach_filter: None,
    reach_unplaced: reach_unplaced(),
    build_seconds: None,
    way_finding: None,
    read_times: Some(|log, _| read_times(log)),
};
