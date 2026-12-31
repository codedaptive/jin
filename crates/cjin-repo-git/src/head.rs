use crate::git_lines::git_lines;
use crate::head_line::head_line;
use std::path::Path;

pub(crate) fn head(top: &Path) -> Result<Option<String>, String> {
    match git_lines(top, &["rev-parse", "--verify", "--quiet", "HEAD^{commit}"]) {
        Ok(lines) => Ok(head_line(&lines)),
        Err(e) if cjin_runner::ended_by_stop(&e) => Err(e),
        Err(_) => Ok(None),
    }
}
