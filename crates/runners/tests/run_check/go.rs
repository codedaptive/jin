use super::support::{check, TempDir};
use checks::{Check, Kind};
use receipts::Verdict;
use runners::TestOutcome;
use std::fs;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, PoisonError, Weak};
use std::time::{SystemTime, UNIX_EPOCH};

static NEXT_SCRATCH: AtomicU64 = AtomicU64::new(0);
static SCRATCH: Mutex<Weak<GoScratch>> = Mutex::new(Weak::new());
static GO_RUN: Mutex<()> = Mutex::new(());

struct GoScratch {
    root: PathBuf,
}

impl Drop for GoScratch {
    fn drop(&mut self) {
        if let Err(error) = fs::remove_dir_all(&self.root) {
            eprintln!("could not remove go scratch {}: {error}", self.root.display());
        }
    }
}

fn go_scratch() -> Arc<GoScratch> {
    let mut shared = SCRATCH.lock().unwrap_or_else(PoisonError::into_inner);
    if let Some(scratch) = shared.upgrade() {
        return scratch;
    }
    let name = format!(
        "jin-runners-go-{}-{}-{}",
        std::process::id(),
        SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos(),
        NEXT_SCRATCH.fetch_add(1, Ordering::Relaxed)
    );
    let scratch = Arc::new(GoScratch { root: std::env::temp_dir().join(name) });
    for dir in ["home", "tmp", "gocache", "gomodcache", "gopath"] {
        fs::create_dir_all(scratch.root.join(dir)).unwrap();
    }
    // Rust tests have no global teardown. Tests that overlap share one scratch, so only the first
    // build is cold; the last holder removes it, unless the binary is killed, as with TempDir.
    *shared = Arc::downgrade(&scratch);
    scratch
}

fn go_env(scratch: &GoScratch) -> Vec<(&'static str, String)> {
    let path = |name: &str| scratch.root.join(name).to_string_lossy().into_owned();
    // go writes telemetry under HOME (it ignores GOTELEMETRY=off) and its build work folder under
    // TMPDIR/GOTMPDIR; GOENV=off reads no config file; -modcacherw keeps the module cache removable.
    let mut env = vec![
        ("HOME", path("home")),
        ("TMPDIR", path("tmp")),
        ("GOTMPDIR", path("tmp")),
        ("XDG_CONFIG_HOME", path("home/.config")),
        ("XDG_CACHE_HOME", path("home/.cache")),
        ("GOCACHE", path("gocache")),
        ("GOMODCACHE", path("gomodcache")),
        ("GOPATH", path("gopath")),
        ("GOENV", "off".into()),
        ("GOPROXY", "off".into()),
        ("GOFLAGS", "-mod=mod -modcacherw".into()),
        ("GOTOOLCHAIN", "local".into()),
    ];
    // On Windows go takes its config folder (and so telemetry) from APPDATA, its home from USERPROFILE and its temp
    // folder from TMP or TEMP, so `go version` run outside a check stays in the scratch too.
    if cfg!(windows) {
        env.extend([
            ("USERPROFILE", path("home")),
            ("APPDATA", path("home/AppData/Roaming")),
            ("LOCALAPPDATA", path("home/AppData/Local")),
            ("TMP", path("tmp")),
            ("TEMP", path("tmp")),
        ]);
    }
    env
}

/// Fails the test unless `go version` runs and exits 0 with the scratch environment: a missing go is "could not
/// finish", never a pass. go has no `--version`, so `require_tool` cannot probe it.
fn require_go(scratch: &GoScratch) {
    let _run = GO_RUN.lock().unwrap_or_else(PoisonError::into_inner);
    let runs = Command::new("go")
        .arg("version")
        .envs(go_env(scratch))
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .is_ok_and(|status| status.success());
    assert!(runs, "could not finish: go version could not run in scratch");
}

fn go_module(dir: &TempDir) {
    fs::write(dir.path("go.mod"), "module example.com/m\n\ngo 1.21\n").unwrap();
}

fn go_check(scratch: &GoScratch, command: &[&str]) -> Check {
    let mut check = check(Kind::Test, Some("go"), command);
    for (name, value) in go_env(scratch) {
        check.env.insert(name.into(), value);
    }
    check
}

fn table_test(scratch: &GoScratch, flag: &str) {
    require_go(scratch);
    let dir = TempDir::new();
    go_module(&dir);
    fs::write(
        dir.path("t_test.go"),
        "package m\n\nimport \"testing\"\n\nfunc TestPass(t *testing.T) {}\nfunc TestTable(t *testing.T) {\n    for _, name := range []string{\"case 1\", \"case_2\"} {\n        t.Run(name, func(t *testing.T) {\n            if name == \"case_2\" {\n                t.Fatal(\"bad row\")\n            }\n        })\n    }\n}\n",
    )
    .unwrap();
    let check = go_check(scratch, &["go", "test", flag, "./..."]);
    let result = {
        let _run = GO_RUN.lock().unwrap_or_else(PoisonError::into_inner);
        dir.run(&check)
    };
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
    let scratch = go_scratch();
    table_test(&scratch, "-json");
}

#[test]
fn verbose_table_entries() {
    let scratch = go_scratch();
    table_test(&scratch, "-v");
}

#[test]
fn plain_form_entries() {
    let scratch = go_scratch();
    require_go(&scratch);
    let dir = TempDir::new();
    go_module(&dir);
    fs::write(
        dir.path("t_test.go"),
        "package m\nimport \"testing\"\nfunc TestPass(t *testing.T) {}\nfunc TestSkip(t *testing.T) { t.Skip(\"not here\") }\n",
    ).unwrap();
    let check = go_check(&scratch, &["go", "test", "./..."]);
    let result = {
        let _run = GO_RUN.lock().unwrap_or_else(PoisonError::into_inner);
        dir.run(&check)
    };
    assert_eq!(result.outcome.verdict, Verdict::Proven, "{}", result.outcome.reason);
    for (name, outcome) in [
        ("TestPass", TestOutcome::Passed),
        ("TestSkip", TestOutcome::Skipped),
    ] {
        let entries: Vec<_> = result.entries.iter().filter(|entry| entry.name == name).collect();
        assert_eq!(entries.len(), 1, "{name}");
        assert_eq!(entries[0].outcome, outcome, "{name}");
    }
}

#[test]
#[ignore = "zone-slow: starts the real go toolchain; run by runners-zone-slow"]
fn only_skipped_tests_are_no_tests() {
    let scratch = go_scratch();
    require_go(&scratch);
    let dir = TempDir::new();
    go_module(&dir);
    fs::write(dir.path("skip_test.go"), "package m\nimport \"testing\"\nfunc TestSkip(t *testing.T) { t.Skip(\"not here\") }\n").unwrap();
    let check = go_check(&scratch, &["go", "test", "-json", "./..."]);
    let result = {
        let _run = GO_RUN.lock().unwrap_or_else(PoisonError::into_inner);
        dir.run(&check)
    };
    assert_eq!(result.outcome.verdict, Verdict::NoTests, "{}", result.outcome.reason);
}

#[cfg(unix)]
#[test]
fn a_run_that_printed_an_absent_module_and_exited_127_is_read_by_its_exit() {
    let dir = TempDir::new();
    super::support::script(
        &dir.outside("go"),
        "if [ \"$1\" = version ]; then echo 'go version go1.21 linux/amd64'; exit 0; fi\n\
         printf '%s\\n' 'main.go:3:8: cannot find module providing package example.com/missing: module example.com/missing: reading https://proxy.golang.org/example.com/missing/@v/list: 404 Not Found'\n\
         exit 127\n",
        "",
    );
    let mut check = check(Kind::Test, Some("go"), &["go", "test", "./..."]);
    check.env.insert("PATH".into(), dir.outside("").to_string_lossy().into_owned());

    let result = dir.run(&check);
    assert_eq!(result.outcome.verdict, Verdict::Broken, "{}", result.outcome.reason);
    assert_eq!(
        result.outcome.reason,
        "exit 127 with no line from the shell naming a program it could not find"
    );
}

#[test]
fn compile_failure_is_failed_without_entries() {
    let scratch = go_scratch();
    require_go(&scratch);
    let dir = TempDir::new();
    go_module(&dir);
    fs::write(dir.path("broken.go"), "package m\nfunc Broken() int { return \"x\" }\n").unwrap();
    let check = go_check(&scratch, &["go", "test", "-json", "./..."]);
    let result = {
        let _run = GO_RUN.lock().unwrap_or_else(PoisonError::into_inner);
        dir.run(&check)
    };
    assert_eq!(result.outcome.verdict, Verdict::Failed, "{}", result.outcome.reason);
    assert!(result.entries.is_empty(), "{:?}", result.entries);
}

#[test]
#[ignore = "zone-slow: starts the real go toolchain; run by runners-zone-slow"]
fn go_tool_version_has_no_go_prefix() {
    let scratch = go_scratch();
    require_go(&scratch);
    let dir = TempDir::new();
    go_module(&dir);
    let check = go_check(&scratch, &["go", "test", "-json", "./..."]);
    let versions = {
        let _run = GO_RUN.lock().unwrap_or_else(PoisonError::into_inner);
        runners::tool_versions(&check, &dir.path(""))
    };
    assert!(versions.get("go").is_some_and(|version| version.starts_with("1.")), "{versions:?}");
}
