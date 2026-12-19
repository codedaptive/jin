use crate::{exit_fault::exit_fault, git_call};
use std::path::Path;

pub fn is_ancestor(top: &Path, a: &str, b: &str) -> Result<bool, String> {
    let args = ["merge-base", "--is-ancestor", a, b];
    let run = git_call(top, &args, None)?;
    match run.status.code() {
        Some(0) => Ok(true),
        Some(1) => Ok(false),
        _ => Err(exit_fault(&args, &run)),
    }
}
