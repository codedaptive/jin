//! untracked_check_files: which untracked check files to name when no check file is tracked.
use super::is_check_file::is_check_file;

/// The check files among `untracked` (repository-relative paths) that are the top's `jin.toml` or lie at or under
/// `asked`, the folder asked relative to the top with `/` separators ("" at the top, which keeps every check file),
/// sorted and each once. A sibling whose name only starts with `asked` (`subway` for `sub`) is not under it.
pub(super) fn untracked_check_files(untracked: &[String], asked: &str) -> Vec<String> {
    let under = format!("{asked}/");
    let mut kept: Vec<String> = untracked
        .iter()
        .filter(|p| is_check_file(p))
        .filter(|p| p.as_str() == "jin.toml" || asked.is_empty() || p.starts_with(&under))
        .cloned()
        .collect();
    kept.sort();
    kept.dedup();
    kept
}
