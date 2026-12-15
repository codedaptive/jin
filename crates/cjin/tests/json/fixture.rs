// codechi:test rit
//! Private state and a small pytest runner shared by the CLI tests.
use ccsrv_db::OpenMode;
use cjin_store_db::{open_store, Database};
use serde_json::Value;
use std::{fs, path::PathBuf, process::Command};

pub(super) struct Fixture(pub(super) PathBuf);

impl Fixture {
    /// Use the checkout read-only with a private configuration and empty state for each test.
    pub(super) fn new() -> Self {
        static NEXT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        let n = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!("gate-{}-{n}", std::process::id()));
        fs::create_dir(&dir).unwrap();
        let fixture = Self(dir);
        fixture.config("");
        fixture
    }

    pub(super) fn config(&self, config: &str) {
        fs::write(self.0.join("jin.toml"), config).unwrap();
    }

    pub(super) fn command(&self) -> Command {
        let mut cmd = Command::new(
            std::env::var_os("CJIN_BIN")
                .unwrap_or_else(|| option_env!("CARGO_BIN_EXE_cjin").expect("set CJIN_BIN").into()),
        );
        cmd.env("CJIN_CONFIG", self.0.join("jin.toml")).env("CJIN_STATE_DIR", &self.0);
        cmd
    }

    pub(super) fn run(&self, args: &[&str], exit: i32) -> Value {
        let out = self.command().args(args).arg("--json").output().unwrap();
        assert_eq!(out.status.code(), Some(exit), "{out:?}");
        let value: Value = serde_json::from_slice(&out.stdout).unwrap_or_else(|err| panic!("{err}: {out:?}"));
        assert_eq!(value["exit"], exit);
        for key in ["inventory", "answered", "ran", "remaining"] {
            assert!(value[key].is_u64(), "{key}: {value}");
        }
        for key in ["tests", "feedback", "findings"] {
            assert!(value[key].is_array(), "{key}: {value}");
        }
        assert!(value.get("refusal").is_some());
        value
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}

impl Fixture {
    pub(super) fn store(&self) -> Database {
        let repo = cjin_repo_git::open_repo(&std::env::current_dir().unwrap()).unwrap();
        open_store(&self.0, &repo.id, OpenMode::Write).unwrap()
    }

    #[cfg(unix)]
    pub(super) fn pytest(&self, count: usize, before_scans: &str) {
        use std::os::unix::fs::PermissionsExt;
        // A tiny stand-in for pytest speaks its listing and single-test protocols.
        let program = self.0.join("runner");
        let python = if cfg!(target_os = "macos") { "/opt/homebrew/bin/python3" } else { "/usr/bin/env python3" };
        let writer = cjin_runner_pytest::SCAN_WRITER;
        fs::write(
            &program,
            format!(
                r#"#!{python}
import sys
{writer}
if sys.argv[1:] == ["--version"]:
    print("fixture")
elif len(sys.argv) == 3 and sys.argv[1] == "-c":
    print(json.dumps(["0" * 64, []]))
elif "--collect-only" in sys.argv:
    for i in range(1, {count} + 1):
        print(f"CJIN_NODE sample.py::test_{{i}}")
    print("CJIN_COUNT {count}")
else:
    {before_scans}
    write_scans(sys.argv[3])
    print("1 passed in 0.01s")
"#
            ),
        )
        .unwrap();
        fs::set_permissions(&program, fs::Permissions::from_mode(0o700)).unwrap();
        self.config(&format!("[[runner]]\nname='p'\nkind='pytest'\nroots=['sample']\nprogram={program:?}"));
    }
}

#[cfg(target_os = "macos")]
pub(super) fn registered(fixture: &Fixture, program: &std::path::Path, count: usize) {
    use cjin_rows::{program_hash, Row, PROGRAM};
    use cjin_store::RegistrationIndex;
    let rows = fixture.store().all_registrations().unwrap();
    assert_eq!(rows.latest_key.len(), count);
    let hash = format!("{}+x", program_hash(&fs::read(program).unwrap()));
    let expected = Row::new(PROGRAM, program.to_str().unwrap(), hash);
    for (test, key) in &rows.latest_key {
        let inputs = &rows.by_test[test][key];
        assert!(inputs.contains(&expected), "{inputs:?}");
        assert!(!inputs.iter().any(|r| r.name.contains("/.hardened/")));
    }
}
