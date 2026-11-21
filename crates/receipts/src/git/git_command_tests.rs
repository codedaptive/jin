use std::ffi::OsString;
use std::path::Path;

use super::git_command;

fn os(items: &[&str]) -> Vec<OsString> {
    items.iter().map(OsString::from).collect()
}

#[test]
fn runs_git_on_the_repository_with_the_args_after_it() {
    let cmd = git_command(Path::new("/tmp/repo"), os(&["ls-tree", "-r", "HEAD"]));
    assert_eq!(cmd.program, OsString::from("git"));
    assert_eq!(cmd.args, os(&["-C", "/tmp/repo", "ls-tree", "-r", "HEAD"]));
    assert_eq!(cmd.cwd, None);
    assert!(cmd.stdin.is_empty());
    assert_eq!(cmd.timeout, None);
}

#[test]
fn clears_the_variables_that_redirect_git() {
    let cmd = git_command(Path::new("/r"), Vec::new());
    let expected = os(&[
        "GIT_DIR",
        "GIT_WORK_TREE",
        "GIT_INDEX_FILE",
        "GIT_PREFIX",
        "GIT_OBJECT_DIRECTORY",
        "GIT_ALTERNATE_OBJECT_DIRECTORIES",
        "GIT_LITERAL_PATHSPECS",
        "GIT_GLOB_PATHSPECS",
        "GIT_NOGLOB_PATHSPECS",
        "GIT_ICASE_PATHSPECS",
        "GIT_COMMON_DIR",
        "GIT_NAMESPACE",
    ]);
    let mut got = cmd.env_remove.clone();
    got.sort();
    let mut want = expected;
    want.sort();
    assert_eq!(got, want);
}

#[test]
fn sets_locale_prompt_and_lock_variables() {
    let cmd = git_command(Path::new("/r"), Vec::new());
    let pairs: Vec<(String, String)> = cmd
        .env
        .iter()
        .map(|(k, v)| (k.to_string_lossy().into_owned(), v.to_string_lossy().into_owned()))
        .collect();
    assert_eq!(
        pairs,
        vec![
            ("LC_ALL".to_owned(), "C".to_owned()),
            ("GIT_TERMINAL_PROMPT".to_owned(), "0".to_owned()),
            ("GIT_OPTIONAL_LOCKS".to_owned(), "0".to_owned()),
        ]
    );
}
