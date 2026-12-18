use cjin_cases::{RunnerConfig, TestCase};
use cjin_runner::Runner;

pub(crate) fn unplaced(ids: &[String], config: &RunnerConfig, runner: &dyn Runner) -> bool {
    ids.iter().filter_map(|id| TestCase::parse(id, config))
        .any(|case| runner.file_of(&case).map_or(true, |path| path.ends_with('/')))
}
