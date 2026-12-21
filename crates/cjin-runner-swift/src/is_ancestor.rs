use std::{path::Path, process::Command};

pub(crate) fn is_ancestor(top: &Path, a: &str, b: &str, end: Option<std::time::Instant>) -> bool {
    let mut git = Command::new("git");
    git.current_dir(top).args(["merge-base", "--is-ancestor", a, b]);
    cjin_runner::run_bounded(&mut git, end).is_ok_and(|end| end.status.is_some_and(|s| s.success()))
}
