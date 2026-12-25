use std::path::Path;

pub(crate) fn head_commit(top: &Path) -> Result<Option<String>, String> {
    let args = ["rev-parse", "--verify", "--quiet", "--end-of-options", "HEAD^{commit}"];
    let run = cjin_runner::git_call(top, &args, None)?;
    match run.status.code() {
        Some(0) => Ok(Some(String::from_utf8_lossy(&run.stdout).trim().to_owned())),
        Some(1) if run.stdout.is_empty() => Ok(None),
        _ => cjin_runner::commit_of(top, "HEAD").map(Some),
    }
}
