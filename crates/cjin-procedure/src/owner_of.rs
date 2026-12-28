use cjin_cases::{JinConfig, TestCase};

pub(crate) fn owner_of(
    config: &JinConfig, runners: &dyn crate::Runners, test: &str,
    prefer_holder: bool,
) -> Result<Option<String>, cjin_runner::RunFault> {
    for runner in &config.runners {
        let Some(case) = TestCase::parse(test, runner) else { continue };
        let kind = runners.runner(&runner.kind);
        let file = kind.file_of(&case)?;
        if prefer_holder && file.ends_with('/') {
            return Ok(Some(kind.holder_of(&case).unwrap_or(file)));
        }
        return Ok(Some(file));
    }
    Ok(None)
}
