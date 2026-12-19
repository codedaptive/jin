use crate::git_failure::git_failure;
use crate::run_git::run_git;
use std::path::Path;

pub fn git_records(dir: &Path, args: &[&str]) -> Result<Vec<String>, String> {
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
    let text = String::from_utf8(output.stdout).map_err(|e| format!("git {}: a path is not UTF-8 ({e})", args.join(" ")))?;
    Ok(text.split('\0').filter(|record| !record.is_empty()).map(str::to_string).collect())
}
