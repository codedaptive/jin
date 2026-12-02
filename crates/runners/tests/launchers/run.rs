use super::support::TempDir;
use checks::Check;
use runners::{run_check_and_versions, CheckRun, RunOptions, Watch};
use std::collections::BTreeMap;
use std::time::Duration;

pub fn run(dir: &TempDir, check: &Check) -> (CheckRun, BTreeMap<String, String>) {
    let watch = Watch { tick: Duration::from_millis(100), ..Watch::default() };
    run_check_and_versions(check, &dir.path(""), &dir.outside("output.log"), &dir.outside("scratch"), &watch, &RunOptions::default())
}
