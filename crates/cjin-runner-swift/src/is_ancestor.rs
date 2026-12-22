use std::path::Path;

pub(crate) fn is_ancestor(top: &Path, a: &str, b: &str) -> bool {
    let mut git = procio::Cmd::new("git");
    git.cwd = Some(top.into());
    git.args.extend(["merge-base", "--is-ancestor", a, b].map(std::ffi::OsString::from));
    cjin_runner::run_bounded(&git).is_ok_and(|end| end.status.is_some_and(|s| s.success()))
}
