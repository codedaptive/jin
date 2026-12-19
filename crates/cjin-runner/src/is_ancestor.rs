use crate::run_bounded;
use std::{path::Path, process::Command};

pub fn is_ancestor(top: &Path, a: &str, b: &str) -> bool {
    let mut git = Command::new("git");
    git.arg("-C").arg(top).args(["merge-base", "--is-ancestor", a, b]);
    run_bounded(&mut git).ok().and_then(|end| end.status).is_some_and(|status| status.success())
}
