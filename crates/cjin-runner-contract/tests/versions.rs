// codechi:test rit
use cjin_cases::RunnerConfig;
use cjin_runner::Runner;

pub(crate) fn check_versions<T>(runner: &dyn Runner, config: &RunnerConfig, run: impl FnOnce() -> T, expected: Option<&[(&str, &str)]>) -> T {
    assert_eq!(runner.tool_versions(config), None);
    let result = run();
    let expected = expected.map(|versions| versions.iter().map(|(name, version)| (name.to_string(), version.to_string())).collect::<Vec<_>>());
    assert_eq!(runner.tool_versions(config), expected);
    assert_eq!(runner.tool_versions(config), expected);
    result
}
