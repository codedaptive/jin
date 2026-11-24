//! `rule_files_reply`: a `config --get core.excludesFile` reply read as the ignore-rule files it names.

use super::git_reply::GitReply;
use super::reply_text::reply_text;
use super::VcsError;
use std::path::{Path, PathBuf};

/// Exit 1 (the key is unset) is no files; any other failure is its `reply_error`. A success is stdout trimmed:
/// blank is no files, otherwise one path, with a leading `~` or `~/` replaced by `home` when there is one (as
/// the fork's `expandUserPath`, 4fdda779 src/extraction/index.ts:554-558, expands it). Other paths are
/// kept as written, neither joined nor checked.
pub(crate) fn rule_files_reply(reply: GitReply, home: Option<&Path>) -> Result<Vec<PathBuf>, VcsError> {
    if let GitReply::Exit { status: Some(1), .. } = reply {
        return Ok(vec![]);
    }
    let text = reply_text(reply)?;
    let path = text.trim();
    if path.is_empty() {
        return Ok(vec![]);
    }
    Ok(vec![expand_home(path, home)])
}

/// `path` with a leading `~` or `~/` replaced by `home`; as written without one, or for `~user` forms.
fn expand_home(path: &str, home: Option<&Path>) -> PathBuf {
    match (home, path.strip_prefix('~')) {
        (Some(home), Some("")) => home.to_path_buf(),
        (Some(home), Some(rest)) if rest.starts_with('/') => home.join(&rest[1..]),
        _ => PathBuf::from(path),
    }
}
