use crate::{git_failure::git_failure, stop_kind_now::stop_kind_now};
use cjin_runner::RunFault;
use std::path::Path;

pub fn git_records(dir: &Path, args: &[&str]) -> Result<Vec<String>, RunFault> {
    let output = cjin_runner::git_call(dir, args, None)?;
    let what = format!("git {}", args.join(" "));
    if let Some(error) = git_failure(&what, stop_kind_now(cjin_runner::stop_requested(), cjin_runner::run_ended_by(true)), &output) {
        return Err(error);
    }
    let text = String::from_utf8(output.stdout).map_err(|e| format!("{what}: a path is not UTF-8 ({e})"))?;
    Ok(text.split('\0').filter(|record| !record.is_empty()).map(str::to_string).collect())
}
