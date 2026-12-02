//! Validation V-2 (Orc-Jin #3913): the time of `proof_at_commit` on a commit of 5,000 files and 1,000 checks in one
//! root `jin.toml`, each check covering one of 100 packages of 25 files, ten checks to a package, and the 2,500 files
//! under `shared/`. Outside the timed span it asserts the answer: 1,000 checks read with no problem, each with a hex
//! key, check 0's key the one its own read gives (`commit_entries` under `pkg000` and `shared`, then `check_key`), two
//! checks over the same code sharing a code hash and two over different code not. It fails (panics) when the run takes
//! the threshold or more: threshold 30 s, Orc-Jin #3913 (aimodel proven 2 h 51)
use std::ffi::OsString;
use std::fs;
use std::path::Path;
use std::time::{Duration, Instant};

use checks::CheckFile;
use receipts::{check_key, commit_entries, proof_at_commit};
use tempfile::TempDir;

const CHECKS: usize = 1_000;
const PACKAGES: usize = 100;
const PER_PACKAGE: usize = 25;
const SHARED: usize = 2_500;
/// V-2's threshold (the header gives its source).
const THRESHOLD: Duration = Duration::from_secs(30);

#[test]
fn v2_proven_many_checks() {
    let repo = TempDir::new().unwrap();
    let head = seed(repo.path());
    let started = Instant::now();
    let proof = proof_at_commit(repo.path(), &head, &|_| Vec::new()).unwrap();
    let took = started.elapsed();
    assert!(proof.problems.is_empty(), "{:?}", proof.problems);
    assert_eq!(proof.checks.len(), CHECKS);
    let is_hex = |text: &str| text.len() == 64 && text.bytes().all(|b| b.is_ascii_hexdigit());
    assert!(proof.checks.iter().all(|check| is_hex(&check.key.code) && is_hex(&check.key.definition)));
    let files = [CheckFile { path: "jin.toml".into(), text: fs::read_to_string(repo.path().join("jin.toml")).unwrap() }];
    let first = checks::read_checks(&files, &|_| true).checks.into_iter().next().unwrap();
    let under = ["pkg000".to_owned(), "shared".to_owned()];
    let own = commit_entries(repo.path(), &head, Some(&under)).unwrap();
    assert_eq!(proof.checks[0].key, check_key(&own, &first, &files).unwrap());
    // Checks i and i + PACKAGES cover the same package under the same rules; checks 0 and 1 cover different ones.
    assert_eq!(proof.checks[0].key.code, proof.checks[PACKAGES].key.code);
    assert_ne!(proof.checks[0].key.code, proof.checks[1].key.code);
    println!("V-2 proof_at_commit {:.2} s ({CHECKS} checks, {} files)", took.as_secs_f64(), PACKAGES * PER_PACKAGE + SHARED);
    // A panic, not `process::exit`: unwinding drops `repo`, so the throwaway repository is removed.
    if took >= THRESHOLD {
        panic!("V-2 took {:.2} s, at or over the threshold {} s", took.as_secs_f64(), THRESHOLD.as_secs());
    }
}

/// Writes the files and the check file into `repo`, commits them and gives the commit's id.
fn seed(repo: &Path) -> String {
    for p in 0..PACKAGES {
        for f in 0..PER_PACKAGE {
            write(repo, &format!("pkg{p:03}/src/f{f:02}.rs"), &format!("fn f{p}_{f}() {{}}\n"));
        }
    }
    for s in 0..SHARED {
        write(repo, &format!("shared/s{:02}/f{s:04}.txt", s % 50), &format!("shared {s}\n"));
    }
    let checks: String = (0..CHECKS)
        .map(|i| {
            let p = i % PACKAGES;
            let ignore = if p.is_multiple_of(2) { "ignore = [\"*.md\"]\n" } else { "" };
            format!("[[check]]\nid = \"v2-check-{i:04}\"\nrun = \"cargo test\"\ncovers = [\"pkg{p:03}\"]\nalso = [\"shared\"]\n{ignore}")
        })
        .collect();
    write(repo, "jin.toml", &checks);
    git(repo, &["init", "-q"]);
    git(repo, &["add", "--all"]);
    git(repo, &["commit", "-q", "-m", "v2"]);
    git(repo, &["rev-parse", "HEAD"])
}

fn write(repo: &Path, path: &str, text: &str) {
    let path = repo.join(path);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}

/// git in `repo` with no system or global configuration and a fixed author, its trimmed output.
fn git(repo: &Path, args: &[&str]) -> String {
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
