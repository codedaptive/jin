use crate::git_call::git_call;
use std::path::Path;

pub fn is_ancestor(top: &Path, a: &str, b: &str) -> Result<bool, String> {
    let (code, _) = git_call(top, &["merge-base", "--is-ancestor", a, b], &[0, 1])?;
    Ok(code == 0)
}
