use super::support::{check, junit_check, script, TempDir, FAILING_XML, PASSING_XML};
use checks::{Kind, MeasureNumber};
use receipts::Verdict;
use runners::{reproduce::reproduce_measure_and_versions_in, Watch};
use std::collections::BTreeMap;
use std::fs;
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

/// This user's own home as a check would see it in HOME: the test process's HOME, or its USERPROFILE on Windows,
/// which often sets no HOME.
fn own_home() -> String {
    std::env::var("HOME").or_else(|_| std::env::var("USERPROFILE")).unwrap()
}

/// This user's own USERPROFILE; empty when unset, as outside Windows, where only the Windows script reads it.
fn own_profile() -> String {
    std::env::var("USERPROFILE").unwrap_or_default()
}

/// The check's words: `sh check.sh`, or `cmd /C check.cmd` on Windows.
fn run() -> &'static [&'static str] {
    if cfg!(windows) { &["cmd", "/C", "check.cmd"] } else { &["sh", "check.sh"] }
}

/// Writes the check's script: `unix` as `check.sh`, or `windows` as `check.cmd` on Windows.
fn write_check(dir: &TempDir, unix: &str, windows: &str) {
    if cfg!(windows) {
        fs::write(dir.path("check.cmd"), windows).unwrap();
    } else {
        fs::write(dir.path("check.sh"), unix).unwrap();
    }
}

fn fixture(dir: &TempDir, unix: &str, windows: &str) {
    let words = run().iter().map(|word| format!("'{word}'")).collect::<Vec<_>>().join(", ");
    fs::write(dir.path("jin.toml"), format!("[[check]]\nid = 'example'\nkind = 'command'\nrun = [{words}]\n")).unwrap();
    write_check(dir, unix, windows);
}

fn watch() -> Watch {
    Watch {
        tick: Duration::from_millis(100),
        kill_grace: Duration::from_secs(1),
        alive_every: None,
        pass_through: false,
    }
}

#[test]
fn reproduces_measure_at_named_commit_and_removes_scratch() {
    let dir = TempDir::new();
    fixture(&dir, "echo speed=50 ops\n", "echo speed=50 ops\r\n");
    let a = commit(&dir);
    write_check(&dir, "echo speed=5 ops\n", "echo speed=5 ops\r\n");
    let b = commit(&dir);
    write_check(&dir, "echo speed=999 ops\n", "echo speed=999 ops\r\n");
    let check = check(Kind::Measure, None, run());
    let numbers = [MeasureNumber { name: "speed".into(), min: Some(10.0), max: None }];

    for (revision, verdict, value) in [(&a, Verdict::Proven, 50.0), (&b, Verdict::Failed, 5.0)] {
        let (result, _) = reproduce_measure_and_versions_in(&check, &numbers, &dir.path(""), revision, &dir.outside("output.log"), &dir.outside("scratch"), &watch(), &dir.outside("cargo-home"));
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
    fixture(&dir, "echo speed=50 ops\n", "echo speed=50 ops\r\n");
    commit(&dir);
    let check = check(Kind::Measure, None, run());
    let numbers = [MeasureNumber { name: "speed".into(), min: Some(10.0), max: None }];

    for revision in ["0000000000000000000000000000000000000000", "no-such-ref", "-x", ""] {
        let (result, _) = reproduce_measure_and_versions_in(&check, &numbers, &dir.path(""), revision, &dir.outside("output.log"), &dir.outside("scratch"), &watch(), &dir.outside("cargo-home"));
        assert_eq!(result.run.outcome.verdict, Verdict::Broken, "{revision:?}: {}", result.run.outcome.reason);
        assert!(result.numbers.is_empty(), "{revision:?}");
        assert!(result.run.report.is_none(), "{revision:?}");
        assert_eq!(fs::read_dir(dir.outside("scratch")).unwrap().count(), 0, "{revision:?}");
    }
}

#[test]
fn reproduce_measure_and_versions_in_records_the_checkouts_tool_version() {
    let dir = TempDir::new();
    fixture(&dir, "exit 0\n", "exit 0\r\n");
    let (home, profile) = (own_home(), own_profile());
    script(
        &dir.path("rustc.sh"),
        &format!("[ \"$HOME\" != '{}' ] || exit 1\nprintf 'rustc 1.70.0 (shim)\\n'\n", home.replace('\'', "'\\''")),
        &format!(
            "if /I \"%HOME%\"==\"{home}\" exit /b 1\r\nif /I \"%USERPROFILE%\"==\"{profile}\" exit /b 1\r\necho rustc 1.70.0 (shim)\r\n"
        ),
    );
    let commit = commit(&dir);
    script(&dir.path("rustc.sh"), "printf 'rustc 1.99.0 (shim)\\n'\n", "echo rustc 1.99.0 (shim)\r\n");
    let mut check = check(Kind::Test, Some("cargo"), run());
    check.env.insert("RUSTC".into(), "./rustc.sh".into());
    fs::create_dir(dir.outside("bin")).unwrap();
    script(&dir.outside("bin").join("cargo"), "echo 'cargo 1.75.0 (shim 2024-01-01)'\n", "echo cargo 1.75.0 (shim 2024-01-01)\r\n");
    let inherited = std::env::var_os("PATH").unwrap_or_default();
    let path = std::env::join_paths(std::iter::once(dir.outside("bin")).chain(std::env::split_paths(&inherited))).unwrap();
    check.env.insert("PATH".into(), path.to_str().unwrap().into());

    // cargo is asked as `cargo --version` from the check's PATH.
    let committed = BTreeMap::from([
        ("cargo".to_owned(), "1.75.0".to_owned()),
        ("rustc".to_owned(), "1.70.0".to_owned()),
    ]);
    for (label, revision, expected, started) in [
        ("committed shim", commit.as_str(), committed, true),
        ("missing commit", "0000000000000000000000000000000000000000", BTreeMap::new(), false),
    ] {
        let (result, versions) = reproduce_measure_and_versions_in(
            &check, &[], &dir.path(""), revision, &dir.outside("output.log"), &dir.outside("scratch"), &watch(),
            &dir.outside("cargo-home"),
        );
        assert_eq!(versions, expected, "{label}");
        assert_eq!(result.run.report.is_some(), started, "{label}");
        assert_eq!(fs::read_dir(dir.outside("scratch")).unwrap().count(), 0, "{label}");
    }
}

#[cfg(unix)]
#[test]
fn reproduce_offline_cargo_failure_reports_how_to_fill_the_cache() {
    let dir = TempDir::new();
    let cargo_home = dir.outside("jin-cargo-home");
    fs::create_dir(&cargo_home).unwrap();
    let inherited_cargo_home = std::env::var_os("CARGO_HOME");
    let check = check(Kind::Command, None, run());
    let error = "error: no matching package named `itoa` found";
    let offline = "cat <<'EOF'\n\
error: no matching package named `itoa` found\n\
location searched: crates.io index\n\
required by package `probe v0.1.0 (/tmp/req82d-probe/crate)`\n\
As a reminder, you're using offline mode (--offline) which can sometimes cause surprising resolution failures, if this error is too confusing you may wish to retry without `--offline`.\n\
EOF\nexit 101\n";
    fixture(&dir, offline, "");
    let offline_revision = commit(&dir);
    fixture(&dir, "echo 'error: no matching package named `itoa` found'\nexit 101\n", "");
    let plain_revision = commit(&dir);

    for (label, revision, expected_verdict) in [
        ("offline", &offline_revision, Verdict::Broken),
        ("not offline", &plain_revision, Verdict::Failed),
    ] {
        let (result, _) = reproduce_measure_and_versions_in(
            &check, &[], &dir.path(""), revision, &dir.outside("output.log"), &dir.outside("scratch"), &watch(),
            &cargo_home,
        );
        assert_eq!(result.run.outcome.verdict, expected_verdict, "{label}: {}", result.run.outcome.reason);
        if expected_verdict == Verdict::Broken {
            let home = inherited_cargo_home.as_deref().map(std::path::Path::new).unwrap_or(cargo_home.as_path());
            let expected = format!("{error}; fill the cargo cache: CARGO_HOME={} cargo fetch", home.display());
            assert_eq!(result.run.outcome.reason, expected, "{label}");
        }
    }
}

#[test]
fn checkout_excludes_untracked_and_ignored_files() {
    let dir = TempDir::new();
    fixture(
        &dir,
        "test ! -e untracked.txt && test ! -e ignored.txt\n",
        "if exist untracked.txt exit /b 1\r\nif exist ignored.txt exit /b 1\r\nexit /b 0\r\n",
    );
    fs::write(dir.path(".gitignore"), "ignored.txt\n").unwrap();
    let revision = commit(&dir);
    fs::write(dir.path("untracked.txt"), "untracked").unwrap();
    fs::write(dir.path("ignored.txt"), "ignored").unwrap();
    let check = check(Kind::Command, None, run());

    let (result, _) = reproduce_measure_and_versions_in(&check, &[], &dir.path(""), &revision, &dir.outside("output.log"), &dir.outside("scratch"), &watch(), &dir.outside("cargo-home"));
    assert_eq!(result.run.outcome.verdict, Verdict::Proven, "{}", result.run.outcome.reason);
}

#[test]
fn check_runs_with_only_listed_variables_and_a_scratch_home() {
    let dir = TempDir::new();
    assert!(std::env::var_os("CARGO_PKG_NAME").is_some(), "cargo must provide CARGO_PKG_NAME");
    let (home, profile) = (own_home(), own_profile());
    // The check fails when HOME is unset or not a folder (`test -d`; `if not defined` and `cd /d` on Windows), when
    // HOME is this user's own home, on Windows also when USERPROFILE is this user's own, and when CARGO_PKG_NAME is set.
    fixture(
        &dir,
        &format!(
            "test -d \"$HOME\" && test \"$HOME\" != '{}' && test -z \"${{CARGO_PKG_NAME+set}}\"\n",
            home.replace('\'', "'\\''")
        ),
        &format!(
            "if not defined HOME exit /b 1\r\ncd /d \"%HOME%\" || exit /b 1\r\nif /I \"%HOME%\"==\"{home}\" exit /b 1\r\nif /I \"%USERPROFILE%\"==\"{profile}\" exit /b 1\r\nif defined CARGO_PKG_NAME exit /b 1\r\nexit /b 0\r\n"
        ),
    );
    let revision = commit(&dir);
    let check = check(Kind::Command, None, run());

    let (result, _) = reproduce_measure_and_versions_in(&check, &[], &dir.path(""), &revision, &dir.outside("output.log"), &dir.outside("scratch"), &watch(), &dir.outside("cargo-home"));
    assert_eq!(result.run.outcome.verdict, Verdict::Proven, "{}", result.run.outcome.reason);
}

#[test]
fn reproduced_check_sees_its_caller_env_names_and_no_other_caller_variable() {
    let dir = TempDir::new();
    let version = std::env::var("CARGO_PKG_VERSION").expect("cargo must provide CARGO_PKG_VERSION");
    assert!(std::env::var_os("CARGO_PKG_NAME").is_some(), "cargo must provide CARGO_PKG_NAME");
    fixture(
        &dir,
        &format!("test \"$CARGO_PKG_VERSION\" = '{}' && test -z \"${{CARGO_PKG_NAME+set}}\"\n", version.replace('\'', "'\\''")),
        &format!("if not \"%CARGO_PKG_VERSION%\"==\"{version}\" exit /b 1\r\nif defined CARGO_PKG_NAME exit /b 1\r\nexit /b 0\r\n"),
    );
    let revision = commit(&dir);

    for (label, caller_env, verdict) in [
        ("unnamed", vec![], Verdict::Failed),
        ("named", vec!["CARGO_PKG_VERSION".into()], Verdict::Proven),
    ] {
        let mut check = check(Kind::Command, None, run());
        check.caller_env = caller_env;
        let (result, _) = reproduce_measure_and_versions_in(&check, &[], &dir.path(""), &revision, &dir.outside("output.log"), &dir.outside("scratch"), &watch(), &dir.outside("cargo-home"));
        assert_eq!(result.run.outcome.verdict, verdict, "{label}: {}", result.run.outcome.reason);
    }
}

#[test]
fn reproduced_junit_check_moves_nothing_in_the_repository() {
    let dir = TempDir::new();
    fs::write(dir.path("results.xml"), FAILING_XML).unwrap();
    fs::write(dir.path("fixture.xml"), PASSING_XML).unwrap();
    let revision = commit(&dir);
    let check = junit_check("cp fixture.xml results.xml", "copy /Y fixture.xml results.xml >nul");

    let (result, _) = reproduce_measure_and_versions_in(&check, &[], &dir.path(""), &revision, &dir.outside("output.log"), &dir.outside("scratch"), &watch(), &dir.outside("cargo-home"));
    assert_eq!(result.run.outcome.verdict, Verdict::Proven, "{}", result.run.outcome.reason);
    assert_eq!(result.run.moved_results, None);
    assert_eq!(result.run.results_file, None);
    assert_eq!(fs::read_to_string(dir.path("results.xml")).unwrap(), FAILING_XML);
    assert!(!dir.path(".jin").exists());
}
