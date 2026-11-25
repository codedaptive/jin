use std::{ffi::OsString, fs, path::Path};
use ccvcslib::{git_env_removes, GitEnvPolicy};
use checks::{Check, CheckFile};
use receipts::{check_cover_paths, check_key, commit_entries, seal_receipt, ReceiptKey, RunScope, SealedReceipt, Verdict};
use crate::support::receipt;

pub const CHECK: &str = "[[check]]\nid = \"unit\"\nrun = \"cargo test\"\ncovers = [\"src\"]\nignore = [\"src/ignored.txt\"]\nenv = { MODE = \"one\" }\nlevel = \"unit\"\n";

pub fn git(repo: &Path, args: &[&str]) -> String {
    let mut all: Vec<OsString> = ["-c", "init.defaultBranch=main", "-c", "protocol.file.allow=always"]
        .iter().map(|s| OsString::from(*s)).collect();
    all.extend(args.iter().map(|s| OsString::from(*s)));
    let env = [
        ("GIT_CONFIG_NOSYSTEM", "1"), ("GIT_CONFIG_GLOBAL", "/dev/null"),
        ("GIT_AUTHOR_NAME", "Test"), ("GIT_AUTHOR_EMAIL", "test@example.invalid"),
        ("GIT_COMMITTER_NAME", "Test"), ("GIT_COMMITTER_EMAIL", "test@example.invalid"),
        ("GIT_TERMINAL_PROMPT", "0"),
    ].iter().map(|(k, v)| (OsString::from(*k), OsString::from(*v))).collect();
    // The inherited git variables ccvcslib's Lifecycle policy removes (`git_env_removes`), so a run from inside a git
    // hook still works on this throwaway repository.
    let env_remove = std::env::vars_os()
        .map(|(name, _)| name)
        .filter(|name| name.to_str().is_some_and(|name| git_env_removes(GitEnvPolicy::Lifecycle, name)))
        .collect();
    let out = procio::run(&procio::Cmd { args: all, cwd: Some(repo.to_path_buf()), env, env_remove, ..procio::Cmd::new("git") }).unwrap();
    assert_eq!(out.code, Some(0), "git {args:?}: {}", String::from_utf8_lossy(&out.stderr));
    String::from_utf8(out.stdout).unwrap().trim().to_owned()
}

pub fn write(repo: &Path, path: &str, text: &str) {
    let path = repo.join(path);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}

pub fn init(repo: &Path) {
    fs::create_dir_all(repo).unwrap();
    git(repo, &["init"]);
    write(repo, "src/main.txt", "original\n");
    write(repo, "src/ignored.txt", "ignored\n");
    write(repo, "other/outside.txt", "outside\n");
    write(repo, "tensile.toml", CHECK);
    commit(repo, "initial");
}

pub fn commit(repo: &Path, message: &str) {
    git(repo, &["add", "--all"]);
    git(repo, &["commit", "-m", message]);
}

pub fn check(text: &str) -> Check {
    let result = checks::read_checks(&[CheckFile { path: "tensile.toml".into(), text: text.into() }], &|_| true);
    assert!(result.problems.is_empty(), "{:?}", result.problems);
    assert_eq!(result.checks.len(), 1);
    result.checks.into_iter().next().unwrap()
}

/// The key of the check over the committed tree at HEAD, a measure's numbers read from HEAD's copy of the check's
/// file, as a proof at HEAD reads them.
pub fn key(repo: &Path, check: &Check) -> ReceiptKey {
    let files = [CheckFile { path: check.file.clone(), text: git(repo, &["show", &format!("HEAD:{}", check.file)]) }];
    let head = git(repo, &["rev-parse", "HEAD"]);
    check_key(&commit_entries(repo, &head, check_cover_paths(check, &[]).as_deref()).unwrap(), check, &files).unwrap()
}

pub fn matching(key: &ReceiptKey, check: &Check, started: u64) -> (SealedReceipt, Vec<String>) {
    let (sealed, _, names) = receipt(RunScope::Whole, "linux-x86_64", started, Verdict::Proven);
    let mut r = sealed.receipt;
    r.check.id = check.id.clone();
    r.check.definition_hash = key.definition.clone();
    r.code.before = key.code.clone();
    r.code.after = key.code.clone();
    (seal_receipt(r), names)
}
