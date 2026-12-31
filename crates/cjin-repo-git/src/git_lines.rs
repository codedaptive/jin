use crate::{git_failure::git_failure, stop_kind_now::stop_kind_now};
use cjin_runner::RunFault;
use std::path::Path;

pub fn git_lines(dir: &Path, args: &[&str]) -> Result<Vec<String>, RunFault> {
    let output = cjin_runner::git_call(dir, args, None)?;
    let what = format!("git {}", args.join(" "));
    if let Some(error) = git_failure(&what, stop_kind_now(cjin_runner::stop_requested(), cjin_runner::run_ended_by(true)), &output) {
        return Err(error);
    }
    Ok(String::from_utf8_lossy(&output.stdout).lines().map(str::to_string).collect())
}
