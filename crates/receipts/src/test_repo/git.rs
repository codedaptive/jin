use ccvcslib::{git_env_removes, GitEnvPolicy};
use std::ffi::OsString;
use std::path::Path;

/// Runs git in `repo` and returns its stdout, trimmed; panics when git fails.
pub(crate) fn git(repo: &Path, args: &[&str]) -> String {
    let mut all: Vec<OsString> =
        ["-c", "init.defaultBranch=main", "-c", "protocol.file.allow=always"].iter().map(OsString::from).collect();
    all.extend(args.iter().map(OsString::from));
    let env = [
        ("GIT_CONFIG_NOSYSTEM", "1"),
        ("GIT_CONFIG_GLOBAL", "/dev/null"),
        ("GIT_AUTHOR_NAME", "Test"),
        ("GIT_AUTHOR_EMAIL", "test@example.invalid"),
        ("GIT_COMMITTER_NAME", "Test"),
        ("GIT_COMMITTER_EMAIL", "test@example.invalid"),
        ("GIT_TERMINAL_PROMPT", "0"),
    ]
    .iter()
    .map(|(k, v)| (OsString::from(k), OsString::from(v)))
    .collect();
    // The inherited git variables ccvcslib's Lifecycle policy removes (`git_env_removes`), so a run from inside a git
    // hook still works on this throwaway repository.
    let env_remove = std::env::vars_os()
        .map(|(name, _)| name)
        .filter(|name| name.to_str().is_some_and(|name| git_env_removes(GitEnvPolicy::Lifecycle, name)))
        .collect();
    let cmd = procio::Cmd { args: all, cwd: Some(repo.to_path_buf()), env, env_remove, ..procio::Cmd::new("git") };
    let out = procio::run(&cmd).unwrap();
    assert_eq!(out.code, Some(0), "git {args:?}: {}", String::from_utf8_lossy(&out.stderr));
    String::from_utf8(out.stdout).unwrap().trim().to_owned()
}
