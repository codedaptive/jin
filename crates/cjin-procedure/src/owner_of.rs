use cjin_cases::{JinConfig, TestCase};

pub(crate) fn owner_of(
    config: &JinConfig, runners: &dyn crate::Runners, test: &str,
    declared: Option<&dyn Fn(&str) -> Result<bool, String>>,
) -> Result<Option<String>, cjin_runner::RunFault> {
    for runner in &config.runners {
        let Some(case) = TestCase::parse(test, runner) else { continue };
        let kind = runners.runner(&runner.kind);
        let file = kind.file_of(&case)?;
        let Some(declared) = declared.filter(|_| file.ends_with('/')) else { return Ok(Some(file)) };
        return Ok(Some(match kind.holder_of(&case) {
            Some(holder) if declared(&holder)? => holder,
            _ => file,
        }));
    }
    Ok(None)
}
