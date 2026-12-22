use crate::run_bounded;
use std::path::Path;

pub fn is_ancestor(top: &Path, a: &str, b: &str) -> bool {
    let mut git = procio::Cmd::new("git");
    git.args = vec!["-C".into(), top.into()];
    git.args.extend(["merge-base", "--is-ancestor", a, b].map(std::ffi::OsString::from));
    run_bounded(&git).ok().and_then(|end| end.status).is_some_and(|status| status.success())
}
