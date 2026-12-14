//! Check the proof, retry and owner finding through the CLI.
use super::*;
use cjin_store::{Observations, RegistrationIndex};

impl Fixture {
    pub(super) fn pytest(&self, count: usize, before_scans: &str) {
        use std::os::unix::fs::PermissionsExt;
        // A tiny stand-in for pytest speaks its listing and single-test protocols.
        let program = self.0.join("runner");
        let python = if cfg!(target_os = "macos") {
            "/opt/homebrew/bin/python3"
        } else {
            "/usr/bin/env python3"
        };
        let writer = cjin_runner_pytest::SCAN_WRITER;
        fs::write(
            &program,
            format!(
                r#"#!{python}
import sys
{writer}
if sys.argv[1:] == ["--version"]:
    print("fixture")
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
        self.config(&format!(
            "[[runner]]\nname='p'\nkind='pytest'\nroots=['sample']\nprogram={program:?}"
        ));
    }

    fn findings(&self) -> String {
        let result = self.command().args(["show", "--findings"]).output().unwrap();
        assert!(result.status.success(), "{result:?}");
        String::from_utf8(result.stdout).unwrap()
    }
}

#[test]
fn a_missing_record_is_retried_and_the_second_fault_reaches_the_owner() {
    let fixture = Fixture::new();
    fixture.pytest(3, "if sys.argv[-1].endswith('test_2'): sys.exit(0)");
    let id = "p:sample.py::test_2";
    for attempt in 1..=3 {
        let value = fixture.run(&["prove", "--record"], 4);
        assert_eq!(value["ran"], if attempt == 1 { 2 } else { 0 });
        assert_eq!(value["answered"], if attempt == 1 { 0 } else { 2 });
        assert_eq!(value["remaining"], 1);
        assert_eq!(value["tests"].as_array().unwrap().len(), 3);
        assert_eq!(value["tests"][0]["test"], "p:sample.py::test_1");
        assert_eq!(value["tests"][1]["test"], "p:sample.py::test_3");
        let pending = &value["tests"][2];
        assert_eq!(pending["test"], id);
        assert_eq!(pending["outcome"], "unproven");
        assert!(pending["result_id"].is_null());
        let message = value["refusal"].as_str().unwrap();
        for part in [id, "cannot read pytest scans", "Repeat the same command"] {
            assert!(message.contains(part), "{message}");
        }
        let db = fixture.store();
        assert!(!db.registrations_index().unwrap().contains_key(id));
        assert!(!db.all_observations().unwrap().keys().any(|(test, _)| test == id));
        let shown = fixture.findings();
        assert_eq!(shown.matches("repeated fault").count(), usize::from(attempt >= 2), "{shown}");
        if attempt >= 2 {
            assert!(shown.contains(message), "{shown}");
        }
    }
    fixture.pytest(3, "pass");
    let fixed = fixture.run(&["prove", "--record"], 0);
    assert_eq!(fixed["ran"], 1);
    assert!(!fixture.findings().contains("repeated fault"));
    assert_eq!(fixed["tests"][2]["test"], id);
    assert_eq!(fixture.run(&["prove"], 0)["answered"], 3);
}

#[test]
fn a_different_diagnosis_breaks_the_streak_but_a_skipped_test_keeps_it() {
    let fixture = Fixture::new();
    fixture.run(&["prove", "--record"], 0);
    fixture.pytest(1, "sys.exit(0)");
    fixture.run(&["prove"], 4);
    fixture.pytest(1, "open(sys.argv[3], 'wb').close(); sys.exit(0)");
    let other = fixture.run(&["prove"], 4);
    assert!(other["refusal"].as_str().unwrap().contains("incomplete pytest scans"));
    assert!(!fixture.findings().contains("repeated fault"));
    fixture.config("");
    fixture.run(&["prove"], 0);
    fixture.pytest(1, "open(sys.argv[3], 'wb').close(); sys.exit(0)");
    fixture.run(&["prove"], 4);
    assert!(fixture.findings().contains("repeated fault"));
}

#[test]
fn a_failed_record_keeps_pending_work_and_outranks_a_failed_history_write() {
    let fixture = Fixture::new();
    fixture.pytest(4, "if sys.argv[-1].endswith('test_2'): sys.exit(0)");
    drop(fixture.store());
    let repo = cjin_repo_git::open_repo(&std::env::current_dir().unwrap()).unwrap();
    let path = cjin_store_db::store_path(&fixture.0, &repo.id);
    rusqlite::Connection::open(path).unwrap().execute_batch("
        CREATE TRIGGER recording BEFORE INSERT ON observations WHEN NEW.test LIKE '%test_3'
        BEGIN SELECT RAISE(ABORT, 'recording failed'); END;
        CREATE TRIGGER history BEFORE INSERT ON last_faults
        BEGIN SELECT RAISE(ABORT, 'history failed'); END;
    ").unwrap();
    let report = fixture.run(&["prove", "--record"], 4);
    let message = report["refusal"].as_str().unwrap();
    assert!(message.contains("cannot read pytest scans") && message.contains("recording failed"), "{message}");
    assert!(!message.contains("history failed"));
    assert_eq!(report["ran"], 1);
    assert_eq!(report["remaining"], 3);
    assert_eq!(report["tests"].as_array().unwrap().len(), 4);
    assert_eq!(fixture.store().all_observations().unwrap().len(), 1);
}

#[test]
fn a_live_child_refuses_only_its_test_with_a_fix() {
    let fixture = Fixture::new();
    fixture.pytest(2, "if sys.argv[-1].endswith('test_1'): import subprocess; subprocess.Popen(['/bin/sleep', '20'])");
    let report = fixture.run(&["prove", "--record"], 3);
    assert_eq!(report["ran"], 1);
    assert_eq!(report["remaining"], 1);
    assert_eq!(report["tests"][0]["test"], "p:sample.py::test_2");
    let message = report["refusal"].as_str().unwrap();
    assert!(message.contains("test_1 left child") && message.contains("wait for every child"), "{message}");
    assert!(!fixture.store().registrations_index().unwrap().contains_key("p:sample.py::test_1"));
}
