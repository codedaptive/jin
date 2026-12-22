use crate::has_stored_result::has_stored_result;
use crate::Runners;
use cjin_cases::{RunnerConfig, TestCase, TestKind};
use std::collections::BTreeMap;

pub(crate) fn members(
    configs: &[RunnerConfig], runners: &dyn Runners, regs: &cjin_store::Registrations,
    built: Vec<(String, String, String)>, files: &[&String], asked: &mut BTreeMap<(String, String), bool>,
) -> Vec<(String, String, String)> {
    built.into_iter().filter(|(test, _, _)| {
        let Some((runner, case)) = configs.iter().find_map(|r| Some((r, TestCase::parse(test, r)?))) else { return true };
        files.iter().any(|file| *asked.entry((case.id.clone(), file.to_string())).or_insert_with(|| {
            runners.runner(&runner.kind).builds_from(&case, file).unwrap_or_else(|| {
                !matches!(case.kind, TestKind::Cargo { .. }) || has_stored_result(regs, &case.id)
            })
        }))
    }).collect()
}
