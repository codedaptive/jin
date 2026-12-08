use super::support::{check, TempDir};
use checks::{Kind, MeasureNumber};
use receipts::Verdict;
use runners::{reproduce::reproduce_measure_and_versions_in, Watch};
use std::fs;
use std::path::Path;
use std::process::Command;

fn git(dir: &Path, args: &[&str]) -> String {
    let output = Command::new("git").args(args).current_dir(dir).output().unwrap();
    assert!(output.status.success(), "git {args:?}: {}", String::from_utf8_lossy(&output.stderr));
    String::from_utf8(output.stdout).unwrap().trim().to_owned()
}

#[test]
fn failed_checkout_is_broken_and_removes_scratch() {
    let dir = TempDir::new();
    let repo = dir.path("");
    let (run, file, script): (&[&str], &str, &str) = if cfg!(windows) {
        (&["cmd", "/C", "check.cmd"], "check.cmd", "echo speed=50 ops\r\n")
    } else {
        (&["sh", "check.sh"], "check.sh", "echo speed=50 ops\n")
    };
    fs::write(dir.path(file), script).unwrap();
    git(&repo, &["add", "-A"]);
    git(&repo, &["-c", "user.name=t", "-c", "user.email=t@example.com", "commit", "-q", "-m", "fixture"]);
    let revision = git(&repo, &["rev-parse", "HEAD"]);
    let tree = git(&repo, &["rev-parse", "HEAD^{tree}"]);
    fs::remove_file(dir.path(&format!(".git/objects/{}/{}", &tree[..2], &tree[2..]))).unwrap();
    assert_eq!(git(&repo, &["rev-parse", "--verify", &format!("{revision}^{{commit}}")]), revision);

    let clone = dir.outside("preflight-clone");
    git(&repo, &["clone", "--quiet", "--shared", "--no-checkout", ".", clone.to_str().unwrap()]);
    let checkout = Command::new("git").args(["checkout", "--quiet", "--detach", &revision]).current_dir(&clone).output().unwrap();
    assert_eq!(checkout.status.code(), Some(128), "{}", String::from_utf8_lossy(&checkout.stderr));

    let check = check(Kind::Measure, None, run);
    let numbers = [MeasureNumber { name: "speed".into(), min: Some(10.0), max: None }];
    let (result, _) = reproduce_measure_and_versions_in(
        &check, &numbers, &repo, &revision, &dir.outside("output.log"), &dir.outside("scratch"), &Watch::default(),
        &dir.outside("cargo-home"),
    );
    assert_eq!(result.run.outcome.verdict, Verdict::Broken, "{}", result.run.outcome.reason);
    assert!(result.run.outcome.reason.contains("checkout"), "{}", result.run.outcome.reason);
    assert_eq!(fs::read_dir(dir.outside("scratch")).unwrap().count(), 0);
}
