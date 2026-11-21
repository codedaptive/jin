use super::support::{check, TempDir};
use checks::{Check, Kind};
use receipts::Verdict;
use runners::TestOutcome;
use std::fs;
use std::process::{Command, Stdio};

fn go_available() -> bool {
    let available = Command::new("go")
        .arg("version")
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .is_ok_and(|status| status.success());
    if !available {
        eprintln!("skipping go runner test: go version could not run successfully");
    }
    available
}

fn go_module(dir: &TempDir) {
    fs::write(dir.path("go.mod"), "module example.com/m\n\ngo 1.21\n").unwrap();
}

fn go_check(dir: &TempDir, command: &[&str]) -> Check {
    let mut check = check(Kind::Test, Some("go"), command);
    // Reuse the machine's Go build cache to avoid recompiling the standard library for every test.
    let cache = Command::new("go").args(["env", "GOCACHE"]).output().ok()
        .filter(|output| output.status.success())
        .map(|output| String::from_utf8_lossy(&output.stdout).trim().to_owned())
        .filter(|path| !path.is_empty())
        .unwrap_or_else(|| dir.outside("gocache").to_string_lossy().into_owned());
    for (name, value) in [
        ("GOPROXY", "off"),
        ("GOFLAGS", "-mod=mod"),
        ("GOTOOLCHAIN", "local"),
        ("GOCACHE", cache.as_str()),
        ("GOPATH", dir.outside("gopath").to_str().unwrap()),
    ] {
        check.env.insert(name.into(), value.into());
    }
    check
}

fn table_test(flag: &str) {
    if !go_available() {
        return;
    }
    let dir = TempDir::new();
    go_module(&dir);
    fs::write(
        dir.path("t_test.go"),
        "package m\n\nimport \"testing\"\n\nfunc TestPass(t *testing.T) {}\nfunc TestTable(t *testing.T) {\n    for _, name := range []string{\"case 1\", \"case_2\"} {\n        t.Run(name, func(t *testing.T) {\n            if name == \"case_2\" {\n                t.Fatal(\"bad row\")\n            }\n        })\n    }\n}\n",
    )
    .unwrap();
    let check = go_check(&dir, &["go", "test", flag, "./..."]);
    let result = dir.run(&check);
    assert_eq!(result.outcome.verdict, Verdict::Failed, "{}", result.outcome.reason);
    let entries: Vec<_> = result.entries.iter().map(|entry| (entry.name.as_str(), entry.outcome)).collect();
    assert_eq!(entries.len(), 4, "{entries:?}");
    for expected in [
        ("TestPass", TestOutcome::Passed),
        ("TestTable/case_1", TestOutcome::Passed),
        ("TestTable/case_2", TestOutcome::Failed),
        ("TestTable", TestOutcome::Failed),
    ] {
        assert!(entries.contains(&expected), "missing {expected:?} in {entries:?}");
    }
    if flag == "-json" {
        let failed = result.entries.iter().find(|entry| entry.name == "TestTable/case_2").unwrap();
        assert!(failed.place.as_deref().is_some_and(|place| place.ends_with("t_test.go:10")), "{:?}", failed.place);
        assert_eq!(failed.message.as_deref(), Some("bad row"));
    }
}

#[test]
fn json_table_entries_and_failure_details() {
    table_test("-json");
}

#[test]
fn verbose_table_entries() {
    table_test("-v");
}

#[test]
fn only_skipped_tests_are_no_tests() {
    if !go_available() {
        return;
    }
    let dir = TempDir::new();
    go_module(&dir);
    fs::write(dir.path("skip_test.go"), "package m\nimport \"testing\"\nfunc TestSkip(t *testing.T) { t.Skip(\"not here\") }\n").unwrap();
    let check = go_check(&dir, &["go", "test", "-json", "./..."]);
    let result = dir.run(&check);
    assert_eq!(result.outcome.verdict, Verdict::NoTests, "{}", result.outcome.reason);
}

#[test]
fn compile_failure_is_failed_without_entries() {
    if !go_available() {
        return;
    }
    let dir = TempDir::new();
    go_module(&dir);
    fs::write(dir.path("broken.go"), "package m\nfunc Broken() int { return \"x\" }\n").unwrap();
    let check = go_check(&dir, &["go", "test", "-json", "./..."]);
    let result = dir.run(&check);
    assert_eq!(result.outcome.verdict, Verdict::Failed, "{}", result.outcome.reason);
    assert!(result.entries.is_empty(), "{:?}", result.entries);
}

#[test]
fn go_tool_version_has_no_go_prefix() {
    if !go_available() {
        return;
    }
    let dir = TempDir::new();
    go_module(&dir);
    let check = go_check(&dir, &["go", "test", "-json", "./..."]);
    let versions = runners::tool_versions(&check, &dir.path(""));
    assert!(versions.get("go").is_some_and(|version| version.starts_with("1.")), "{versions:?}");
}
