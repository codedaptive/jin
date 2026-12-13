use std::path::Path;

use checks::Check;

use crate::run::reader_for;
use crate::runner::{CANNOT_NAME, NO_TEST_NAMED};

const COMMAND_CHECK: &str = "a command check runs whole";

pub fn reach_command_or_reason(check: &Check, files: &[String], repo_root: &Path) -> Result<Vec<String>, String> {
    let reader = reader_for(check).map_err(|_| CANNOT_NAME)?;
    let runner = reader.runner().ok_or(COMMAND_CHECK)?;
    let narrow = runner.reach_command.ok_or(CANNOT_NAME)?;
    let folder = check.file.rsplit_once('/').map(|(folder, _)| folder);
    let kept: Vec<String> = files
        .iter()
        .filter_map(|file| match folder {
            Some(folder) => file.strip_prefix(folder)?.strip_prefix('/').map(str::to_owned),
            None => Some(file.clone()),
        })
        .collect();
    if kept.is_empty() {
        return Err(NO_TEST_NAMED.to_string());
    }
    let absolute = folder.map_or_else(|| repo_root.to_path_buf(), |folder| repo_root.join(folder));
    narrow(&check.run, &kept, &absolute, folder.is_none())
}
