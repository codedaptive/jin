use super::broken_phrases::BROKEN_PHRASES;
use super::failed_command::failed_command;
use super::pinning_files::pinning_files;
use super::reach_command::reach_command;
use super::reach_unplaced::reach_unplaced;
use super::read_times::read_times;
use super::vitest_probe_plan::vitest_probe_plan;
use super::vitest_read::vitest_read;
use super::vitest_version_probe::vitest_version_probe;
use super::vitest_versions::vitest_versions;
use crate::runner::CANNOT_NAME;
use crate::runner::Runner;

pub(crate) const RUNNER: Runner = Runner {
    name: "vitest",
    pinning_files: pinning_files(),
    tools: &["node"],
    versions: Some(vitest_versions),
    version_probe: Some(vitest_version_probe),
    probe_plan: Some(vitest_probe_plan),
    read_run: Some(vitest_read),
    broken_phrases: BROKEN_PHRASES,
    results_file: false,
    named_command: Some(failed_command),
    reach_command: Some(|run, files, folder, at_top| {
        reach_command(run, files, folder, at_top).ok_or_else(|| CANNOT_NAME.to_string())
    }),
    reach_filter: None,
    reach_unplaced: reach_unplaced(),
    build_seconds: None,
    way_finding: None,
    read_times: Some(|log, _| read_times(log)),
};
