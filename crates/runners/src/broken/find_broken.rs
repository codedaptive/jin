use super::disk_full::DISK_FULL;

/// The first of a run's `lines`, already without colour (`RunLog::plain_lines`), that says the run broke: the first,
/// in output order, that contains a phrase from `builtin` (the runner's own), `extra` (the check's `broken_when`) or
/// `DISK_FULL` (the operating system's full-disk lines, read whatever `builtin` and `extra` hold), ignoring case.
/// Each line is trimmed before it is matched, so a phrase's edge spaces never match a line's indentation, and comes
/// back trimmed, as the broken reason. Empty phrases are left out, since an empty phrase is in every line.
pub fn find_broken(lines: impl IntoIterator<Item = String>, builtin: &[&str], extra: &[String]) -> Option<String> {
    let phrases: Vec<String> = builtin
        .iter()
        .copied()
        .chain(extra.iter().map(String::as_str))
        .chain(DISK_FULL.iter().copied())
        .filter(|phrase| !phrase.is_empty())
        .map(str::to_lowercase)
        .collect();
    lines.into_iter().find_map(|line| {
        let trimmed = line.trim();
        let lower = trimmed.to_lowercase();
        phrases.iter().any(|phrase| lower.contains(phrase.as_str())).then(|| trimmed.to_string())
    })
}
