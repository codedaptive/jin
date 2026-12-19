use crate::git_failure::git_failure;
use crate::run_git::run_git;
use std::path::Path;

pub fn git_lines(dir: &Path, args: &[&str]) -> Result<Vec<String>, String> {
    let output = run_git(dir, args, None)?;
    if !output.status.success() {
        let what = format!("git {}", args.join(" "));
        return Err(git_failure(
            &what,
            output.status.code().is_none(),
            cjin_runner::stop_requested(),
            format!("{what}: {}", String::from_utf8_lossy(&output.stderr).trim()),
        ));
    }
    Ok(String::from_utf8_lossy(&output.stdout).lines().map(str::to_string).collect())
}
