use crate::git_call::git_call;
use std::path::Path;

pub fn commit_of(top: &Path, rev: &str) -> Result<String, String> {
    let (_, stdout) = git_call(top, &["rev-parse", "--verify", "--end-of-options", &format!("{rev}^{{commit}}")], &[0])?;
    Ok(stdout.trim().to_owned())
}
