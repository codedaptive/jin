use std::path::PathBuf;

pub(crate) fn live_folders(porcelain: &[String]) -> Vec<PathBuf> {
    porcelain.iter().filter_map(|record| record.strip_prefix("worktree ")).map(PathBuf::from).collect()
}

#[cfg(test)]
#[path = "live_folders_tests.rs"]
mod tests;
