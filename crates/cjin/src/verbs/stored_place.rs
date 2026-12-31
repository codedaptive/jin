use cjin_cases::{own_root, source_key, FileRole, RunnerConfig, TestCase};
use cjin_procedure::{newest_kept_roles, Runners};
use cjin_store::Store;

pub(crate) fn stored_place(
    db: &dyn Store,
    configs: &[RunnerConfig],
    runners: &dyn Runners,
    test: &str,
) -> Result<Option<(String, bool)>, String> {
    let Some((runner, case)) = configs.iter().find_map(|r| Some((r, TestCase::parse(test, r)?))) else {
        return Ok(None);
    };
    let file = match runners.runner(&runner.kind).stored_file_of(&case)? {
        Some(path) if !path.ends_with('/') => path,
        _ => return Ok(None),
    };
    let source = own_root(configs, &source_key(&runner.name, &file));
    Ok(newest_kept_roles(db, &source)?
        .and_then(|roles| roles.role_of(&file))
        .map(|role| (file, role == FileRole::ProductWithTests)))
}
