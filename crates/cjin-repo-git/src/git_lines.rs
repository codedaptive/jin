use crate::git_failure::git_failure;
use std::path::Path;

pub fn git_lines(dir: &Path, args: &[&str]) -> Result<Vec<String>, String> {
    let output = cjin_runner::git_call(dir, args, None)?;
    let what = format!("git {}", args.join(" "));
    if let Some(error) = git_failure(&what, cjin_runner::stop_requested(), &output) {
        return Err(error);
    }
    Ok(String::from_utf8_lossy(&output.stdout).lines().map(str::to_string).collect())
}
