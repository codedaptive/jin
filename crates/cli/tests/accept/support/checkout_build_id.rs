/// Whether a version line names a checkout commit, optionally followed by its dirty-tree hash.
pub fn checkout_build_id(version_line: &str) -> bool {
    let Some(line) = version_line.strip_prefix("ccjin ") else { return false };
    let Some((version, id)) = line.split_once(" (build ") else { return false };
    let Some(id) = id.strip_suffix(')') else { return false };
    if version.is_empty() || version.chars().any(char::is_whitespace) {
        return false;
    }
    let (commit, dirty) = id.split_once('+').map_or((id, None), |(commit, dirty)| (commit, Some(dirty)));
    let hex = |s: &str| s.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b));
    commit.len() == 40 && hex(commit) && dirty.is_none_or(|s| s.len() == 12 && hex(s))
}
