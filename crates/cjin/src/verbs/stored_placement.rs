use super::placement::Placement;
use cjin_cases::{RunnerConfig, TestCase};

pub(crate) fn stored_placement(
    db: &dyn cjin_store::Store,
    configs: &[RunnerConfig],
    runners: &dyn cjin_procedure::Runners,
    test: &str,
) -> Result<Placement, String> {
    if let Some((file, _)) = super::stored_place::stored_place(db, configs, runners, test)? {
        return Ok(Some((file, None)));
    }
    let Some((runner, case)) = configs.iter().find_map(|r| Some((r, TestCase::parse(test, r)?))) else {
        return Ok(None);
    };
    let folder = case.file();
    if !folder.ends_with('/') {
        return Ok(None);
    }
    Ok(Some((folder, runners.runner(&runner.kind).holder_of(&case))))
}
