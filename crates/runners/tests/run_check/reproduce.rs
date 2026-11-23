use super::support::{check, TempDir};
use checks::{Kind, MeasureNumber};
use receipts::Verdict;
use runners::{reproduce::{reproduce, reproduce_measure, reproduce_measure_and_versions}, Watch};
use std::collections::BTreeMap;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::process::Command;
use std::time::Duration;

fn git(dir: &TempDir, args: &[&str]) -> String {
    let output = Command::new("git").args(args).current_dir(dir.path("")).output().unwrap();
    assert!(output.status.success(), "git {args:?}: {}", String::from_utf8_lossy(&output.stderr));
    String::from_utf8(output.stdout).unwrap().trim().to_owned()
}

fn commit(dir: &TempDir) -> String {
    git(dir, &["add", "-A"]);
    git(dir, &["-c", "user.name=t", "-c", "user.email=t@example.com", "commit", "-q", "-m", "fixture"]);
    git(dir, &["rev-parse", "HEAD"])
}

fn fixture(dir: &TempDir, script: &str) {
    fs::write(dir.path("tensile.toml"), "[[check]]\nid = 'example'\nkind = 'command'\nrun = ['sh', 'check.sh']\n").unwrap();
    fs::write(dir.path("check.sh"), script).unwrap();
}

fn watch() -> Watch {
    Watch {
        hang_window: Duration::from_secs(60),
        tick: Duration::from_millis(100),
        kill_grace: Duration::from_secs(1),
        alive_every: None,
    }
}

#[test]
fn reproduces_the_named_commit_and_removes_scratch() {
    let dir = TempDir::new();
    fixture(&dir, "echo from-A\nexit 0\n");
    let a = commit(&dir);
    fs::write(dir.path("check.sh"), "echo from-B\nexit 1\n").unwrap();
    let b = commit(&dir);
    let check = check(Kind::Command, None, &["sh", "check.sh"]);

    for (revision, verdict, output) in [(&a, Verdict::Proven, "from-A"), (&b, Verdict::Failed, "from-B")] {
        let result = reproduce(&check, &dir.path(""), revision, &dir.outside("output.log"), &dir.outside("scratch"), &watch());
        assert_eq!(result.outcome.verdict, verdict, "{revision}: {}", result.outcome.reason);
        assert!(fs::read_to_string(dir.outside("output.log")).unwrap().contains(output));
        assert_eq!(fs::read_dir(dir.outside("scratch")).unwrap().count(), 0, "{revision}");
    }
}

#[test]
fn reproduces_measure_at_named_commit_and_removes_scratch() {
    let dir = TempDir::new();
    fixture(&dir, "echo speed=50 ops\n");
    let a = commit(&dir);
    fs::write(dir.path("check.sh"), "echo speed=5 ops\n").unwrap();
    let b = commit(&dir);
    fs::write(dir.path("check.sh"), "echo speed=999 ops\n").unwrap();
    let check = check(Kind::Measure, None, &["sh", "check.sh"]);
    let numbers = [MeasureNumber { name: "speed".into(), min: Some(10.0), max: None }];

    for (revision, verdict, value) in [(&a, Verdict::Proven, 50.0), (&b, Verdict::Failed, 5.0)] {
        let result = reproduce_measure(&check, &numbers, &dir.path(""), revision, &dir.outside("output.log"), &dir.outside("scratch"), &watch());
        assert_eq!(result.run.outcome.verdict, verdict, "{revision}: {}", result.run.outcome.reason);
        assert_eq!(result.numbers.len(), 1, "{revision}");
        assert_eq!(result.numbers[0].name, "speed", "{revision}");
        assert_eq!(result.numbers[0].value, value, "{revision}");
        assert_eq!(result.numbers[0].unit, "ops", "{revision}");
        assert!(result.run.results_file.is_none(), "{revision}");
        assert_eq!(fs::read_dir(dir.outside("scratch")).unwrap().count(), 0, "{revision}");
    }
}

#[test]
fn measure_with_bad_commit_is_broken_and_removes_scratch() {
    let dir = TempDir::new();
    fixture(&dir, "echo speed=50 ops\n");
    commit(&dir);
    let check = check(Kind::Measure, None, &["sh", "check.sh"]);
    let numbers = [MeasureNumber { name: "speed".into(), min: Some(10.0), max: None }];

    for revision in ["0000000000000000000000000000000000000000", "no-such-ref", "-x", ""] {
        let result = reproduce_measure(&check, &numbers, &dir.path(""), revision, &dir.outside("output.log"), &dir.outside("scratch"), &watch());
        assert_eq!(result.run.outcome.verdict, Verdict::Broken, "{revision:?}: {}", result.run.outcome.reason);
        assert!(result.numbers.is_empty(), "{revision:?}");
        assert!(result.run.report.is_none(), "{revision:?}");
        assert_eq!(fs::read_dir(dir.outside("scratch")).unwrap().count(), 0, "{revision:?}");
    }
}

#[test]
fn reproduce_measure_and_versions_records_the_checkouts_tool_version() {
    let dir = TempDir::new();
    fixture(&dir, "exit 0\n");
    let home = std::env::var("HOME").unwrap().replace('\'', "'\\''");
    fs::write(dir.path("rustc.sh"), format!(
        "#!/bin/sh\n[ \"$HOME\" != '{home}' ] || exit 1\nprintf 'rustc 1.70.0 (shim)\\n'\n"
    )).unwrap();
    fs::set_permissions(dir.path("rustc.sh"), fs::Permissions::from_mode(0o755)).unwrap();
    let commit = commit(&dir);
    fs::write(dir.path("rustc.sh"), "#!/bin/sh\nprintf 'rustc 1.99.0 (shim)\\n'\n").unwrap();
    let mut check = check(Kind::Test, Some("cargo"), &["sh", "check.sh"]);
    check.env.insert("RUSTC".into(), "./rustc.sh".into());

    for (label, revision, expected, started) in [
        ("committed shim", commit.as_str(), BTreeMap::from([("rustc".to_owned(), "1.70.0".to_owned())]), true),
        ("missing commit", "0000000000000000000000000000000000000000", BTreeMap::new(), false),
    ] {
        let (result, versions) = reproduce_measure_and_versions(
            &check, &[], &dir.path(""), revision, &dir.outside("output.log"), &dir.outside("scratch"), &watch(),
        );
        assert_eq!(versions, expected, "{label}");
        assert_eq!(result.run.report.is_some(), started, "{label}");
        assert_eq!(fs::read_dir(dir.outside("scratch")).unwrap().count(), 0, "{label}");
    }
}

#[test]
fn checkout_excludes_untracked_and_ignored_files() {
    let dir = TempDir::new();
    fixture(&dir, "test ! -e untracked.txt && test ! -e ignored.txt\n");
    fs::write(dir.path(".gitignore"), "ignored.txt\n").unwrap();
    let revision = commit(&dir);
    fs::write(dir.path("untracked.txt"), "untracked").unwrap();
    fs::write(dir.path("ignored.txt"), "ignored").unwrap();
    let check = check(Kind::Command, None, &["sh", "check.sh"]);

    let result = reproduce(&check, &dir.path(""), &revision, &dir.outside("output.log"), &dir.outside("scratch"), &watch());
    assert_eq!(result.outcome.verdict, Verdict::Proven, "{}", result.outcome.reason);
}

#[test]
fn unknown_or_invalid_commit_is_broken_and_removes_scratch() {
    let dir = TempDir::new();
    fixture(&dir, "exit 0\n");
    commit(&dir);
    let check = check(Kind::Command, None, &["sh", "check.sh"]);

    for revision in ["0000000000000000000000000000000000000000", "no-such-ref", "-x", ""] {
        let result = reproduce(&check, &dir.path(""), revision, &dir.outside("output.log"), &dir.outside("scratch"), &watch());
        assert_eq!(result.outcome.verdict, Verdict::Broken, "{revision:?}: {}", result.outcome.reason);
        assert!(result.report.is_none(), "{revision:?}");
        assert_eq!(fs::read_dir(dir.outside("scratch")).unwrap().count(), 0, "{revision:?}");
    }
}

#[test]
fn check_runs_with_only_listed_variables_and_a_scratch_home() {
    let dir = TempDir::new();
    assert!(std::env::var_os("CARGO_PKG_NAME").is_some(), "cargo must provide CARGO_PKG_NAME");
    let home = std::env::var("HOME").unwrap().replace('\'', "'\\''");
    fixture(&dir, &format!(
        "test -d \"$HOME\" && test \"$HOME\" != '{home}' && test -z \"${{CARGO_PKG_NAME+set}}\"\n"
    ));
    let revision = commit(&dir);
    let check = check(Kind::Command, None, &["sh", "check.sh"]);

    let result = reproduce(&check, &dir.path(""), &revision, &dir.outside("output.log"), &dir.outside("scratch"), &watch());
    assert_eq!(result.outcome.verdict, Verdict::Proven, "{}", result.outcome.reason);
}
