use crate::git;
use std::ffi::OsStr;
use std::path::Path;

#[test]
fn runs_git_in_top_without_an_inherited_git_dir() {
    let command = git(Path::new("some/top"));
    assert_eq!(command.get_program(), "git");
    assert_eq!(command.get_args().collect::<Vec<_>>(), ["-C", "some/top"]);
    assert!(command.get_envs().any(|entry| entry == (OsStr::new("GIT_DIR"), None)));
}
