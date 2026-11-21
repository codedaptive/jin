//! `commit_arg`: the commit a caller names, refused before it reaches git when it cannot be one.

/// `commit` when git may be given it as a revision; else the reason. Empty, starting with `-` (git would read an
/// option), or holding whitespace or a control character (no revision name holds one) is refused.
pub(crate) fn commit_arg(commit: &str) -> Result<&str, String> {
    if commit.is_empty() {
        return Err("no commit named".to_owned());
    }
    if commit.starts_with('-') {
        return Err(format!("the commit {commit:?} starts with '-'"));
    }
    if commit.chars().any(|c| c.is_whitespace() || c.is_control()) {
        return Err(format!("the commit {commit:?} holds whitespace or a control character"));
    }
    Ok(commit)
}
