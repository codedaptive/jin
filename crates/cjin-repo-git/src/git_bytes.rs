use crate::git_failure::git_failure;
use std::path::Path;

pub(crate) fn git_bytes(dir: &Path, args: &[&str], what: &str) -> Result<Vec<u8>, String> {
    let run = cjin_runner::git_call(dir, args, None)?;
    if let Some(error) = git_failure(what, args, cjin_runner::stop_requested(), &run) {
        return Err(error);
    }
    Ok(run.stdout)
}
