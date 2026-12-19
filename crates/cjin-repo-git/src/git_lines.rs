use std::path::Path;

pub fn git_lines(dir: &Path, args: &[&str]) -> Result<Vec<String>, String> {
    let output = cjin_runner::git_call(dir, args, None)?;
    if !output.status.success() {
        return Err(format!("git {}: {}", args.join(" "), String::from_utf8_lossy(&output.stderr).trim()));
    }
    Ok(String::from_utf8_lossy(&output.stdout).lines().map(str::to_string).collect())
}
