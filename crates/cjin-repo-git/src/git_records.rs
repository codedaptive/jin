use crate::git_failure::git_failure;
use crate::run_git::run_git;
use std::path::Path;

pub fn git_records(dir: &Path, args: &[&str]) -> Result<Vec<String>, String> {
    let output = run_git(dir, args, None)?;
    let what = format!("git {}", args.join(" "));
    if let Some(error) = git_failure(&what, cjin_runner::stop_requested(), &output) {
        return Err(error);
    }
    let text = String::from_utf8(output.stdout).map_err(|e| format!("{what}: a path is not UTF-8 ({e})"))?;
    Ok(text.split('\0').filter(|record| !record.is_empty()).map(str::to_string).collect())
}
