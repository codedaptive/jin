use std::{ffi::OsString, fs, path::Path};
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
    let env_remove = ["GIT_DIR", "GIT_WORK_TREE", "GIT_INDEX_FILE", "GIT_PREFIX", "GIT_OBJECT_DIRECTORY",
        "GIT_ALTERNATE_OBJECT_DIRECTORIES", "GIT_COMMON_DIR", "GIT_NAMESPACE", "GIT_LITERAL_PATHSPECS",
        "GIT_GLOB_PATHSPECS", "GIT_NOGLOB_PATHSPECS", "GIT_ICASE_PATHSPECS"]
        .iter().map(|s| OsString::from(*s)).collect();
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

/// The key of the check over the committed tree at HEAD.
pub fn key(repo: &Path, check: &Check) -> ReceiptKey {
    check_key(&commit_entries(repo, "HEAD", check_cover_paths(check, &[]).as_deref()).unwrap(), check).unwrap()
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
