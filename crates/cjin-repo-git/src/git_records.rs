use crate::run_git::run_git;
use std::path::Path;

pub fn git_records(dir: &Path, args: &[&str]) -> Result<Vec<String>, String> {
    let output = run_git(dir, args, None)?;
    if !output.status.success() {
        return Err(format!("git {}: {}", args.join(" "), String::from_utf8_lossy(&output.stderr).trim()));
    }
    let text = String::from_utf8(output.stdout).map_err(|e| format!("git {}: a path is not UTF-8 ({e})", args.join(" ")))?;
    Ok(text.split('\0').filter(|record| !record.is_empty()).map(str::to_string).collect())
}
