use cjin_cases::{RunnerConfig, TestCase, TestKind};
use cjin_procedure::Runners;

pub(crate) fn stored_place(
    configs: &[RunnerConfig],
    runners: &dyn Runners,
    test: &str,
) -> Result<Option<(String, bool)>, String> {
    let Some((runner, case)) = configs.iter().find_map(|r| Some((r, TestCase::parse(test, r)?))) else {
        return Ok(None);
    };
    let kind = runners.runner(&runner.kind);
    let file = match kind.stored_file_of(&case)? {
        Some(path) if !path.ends_with('/') => path,
        _ => return Ok(None),
    };
    let product = match &case.kind {
        TestKind::Cargo { kind: k, .. } if k == "doc" => true,
        TestKind::Cargo { kind: k, .. } if k == "unit" || k == "bin" => !kind.stored_is_test_module(&file),
        _ => false,
    };
    Ok(Some((file, product)))
}
