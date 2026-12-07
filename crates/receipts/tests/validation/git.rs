//! Runs git in a throwaway repository for validation tests.
use std::ffi::OsString;
use std::path::Path;

/// git in `repo` with no system or global configuration and a fixed author, its trimmed output.
pub(crate) fn git(repo: &Path, args: &[&str]) -> String {
    let env = [
        ("GIT_CONFIG_NOSYSTEM", "1"),
        ("GIT_CONFIG_GLOBAL", "/dev/null"),
        ("GIT_AUTHOR_NAME", "V2"),
        ("GIT_AUTHOR_EMAIL", "v2@example.invalid"),
        ("GIT_COMMITTER_NAME", "V2"),
        ("GIT_COMMITTER_EMAIL", "v2@example.invalid"),
    ]
    .iter()
    .map(|(k, v)| (OsString::from(*k), OsString::from(*v)))
    .collect();
    let out = procio::run(&procio::Cmd {
        args: args.iter().map(OsString::from).collect(),
        cwd: Some(repo.to_path_buf()),
        env,
        env_remove: vec!["GIT_DIR".into(), "GIT_WORK_TREE".into(), "GIT_INDEX_FILE".into()],
        ..procio::Cmd::new("git")
    })
    .unwrap();
    assert_eq!(out.code, Some(0), "git {args:?}: {}", String::from_utf8_lossy(&out.stderr));
    String::from_utf8(out.stdout).unwrap().trim().to_owned()
}
