use crate::builds_from_once::BuildsFromOnce;
use crate::has_stored_result::has_stored_result;
use cjin_cases::{RunnerConfig, TestCase, TestKind};

pub(crate) fn built_member(
    once: &BuildsFromOnce, configs: &[RunnerConfig], regs: &cjin_store::Registrations, test: &str, files: &[&String],
) -> bool {
    let Some(case) = configs.iter().find_map(|r| TestCase::parse(test, r)) else { return true };
    files.iter().any(|file| once.ask(&case, file).unwrap_or_else(|| {
        !matches!(case.kind, TestKind::Cargo { .. }) || has_stored_result(regs, &case.id)
    }))
}
