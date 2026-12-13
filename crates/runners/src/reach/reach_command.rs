use std::path::Path;

use checks::Check;

use super::reach_command_or_reason::reach_command_or_reason;

pub fn reach_command(check: &Check, files: &[String], repo_root: &Path) -> Option<Vec<String>> {
    reach_command_or_reason(check, files, repo_root).ok()
}
