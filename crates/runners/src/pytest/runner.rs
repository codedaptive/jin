use super::broken_phrases::BROKEN_PHRASES;
use super::failed_command::failed_command;
use super::pinning_files::pinning_files;
use super::pytest_probe_plan::pytest_probe_plan;
use super::pytest_read::pytest_read;
use super::pytest_version_probe::pytest_version_probe;
use super::pytest_versions::pytest_versions;
use super::reach_unplaced::reach_unplaced;
use super::read_times::read_times;
use crate::runner::CANNOT_NAME;
use crate::runner::Runner;

pub(crate) const RUNNER: Runner = Runner {
    name: "pytest",
    pinning_files: pinning_files(),
    tools: &[],
    versions: Some(pytest_versions),
    version_probe: Some(pytest_version_probe),
    probe_plan: Some(pytest_probe_plan),
    read_run: Some(pytest_read),
    broken_phrases: BROKEN_PHRASES,
    results_file: false,
    named_command: Some(failed_command),
    reach_command: Some(|run, files, _, _| failed_command(run, files).ok_or_else(|| CANNOT_NAME.to_string())),
    reach_filter: None,
    reach_unplaced: reach_unplaced(),
    build_seconds: None,
    way_finding: None,
    read_times: Some(|log, _| read_times(log)),
};
