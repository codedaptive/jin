// codechi:test rit
use cjin_cases::RunnerConfig;
use cjin_runner::Runner;
use std::path::Path;

pub(crate) fn check_versions<T>(
    runner: &dyn Runner, config: &RunnerConfig, root: &Path, run: impl FnOnce() -> T,
    expected: Option<&[(&str, &str)]>,
) -> T {
    assert_eq!(runner.tool_versions(config, root), None);
    let result = run();
    let versions = runner.tool_versions(config, root);
    let actual = versions.as_ref().map(|pairs| {
        pairs.iter().map(|(name, version)| (name.as_str(), version.as_str())).collect::<Vec<_>>()
    });
    assert_eq!(actual.as_deref(), expected);
    result
}
