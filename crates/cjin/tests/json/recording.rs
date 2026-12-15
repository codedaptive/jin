//! Run more than one source or trace through the real proof command.
use super::*;
use cjin_store::{Batches, Inventories, RegistrationIndex};

#[cfg(target_os = "macos")]
#[test]
fn entitled_log_refuses_only_its_listing_and_can_be_retried() {
    let fixture = Fixture::new();
    fixture.pytest(1, "pass");
    let program = fixture.0.join("runner");
    let original = fs::read_to_string(&program).unwrap();
    let listing = original.replace("    for i in range", r#"    if sys.argv[-1] == 'integration':
        import subprocess
        try:
            subprocess.run(['/usr/bin/log', 'help'])
        except OSError:
            pass
        print("CJIN_NODE integration.py::test_launch")
        print("CJIN_COUNT 1")
        sys.exit(0)
    for i in range"#);
    fs::write(&program, listing).unwrap();
    fixture.config(&format!("[[runner]]\nname='p'\nkind='pytest'\nroots=['integration','sample']\nprogram={program:?}"));
    let report = fixture.run(&["prove", "--record"], 3);
    assert_eq!(report["ran"], 1);
    assert_eq!(report["remaining"], 1);
    assert_eq!(report["tests"][1]["test"], "p:integration.py::test_launch");
    let message = report["refusal"].as_str().unwrap();
    for part in ["integration", "/usr/bin/log", "entitlements"] {
        assert!(message.contains(part), "{message}");
    }
    assert_eq!(report["tests"][1]["why"][0], message);
    let db = fixture.store();
    assert!(!db.is_recorded(&cjin_evaluator::platform()).unwrap());
    assert!(db.inventories_of("p:integration").unwrap().is_empty());
    assert_eq!(db.registrations_index().unwrap().len(), 1);
    drop(db);
    fs::write(&program, original.replace("sample.py", "{sys.argv[-1]}.py")).unwrap();
    assert_eq!(fixture.run(&["prove", "--record"], 0)["remaining"], 0);
}

#[test]
fn unknown_listing_size_cannot_complete_recording() {
    let fixture = Fixture::new();
    fixture.pytest(0, "pass");
    let program = fixture.0.join("runner");
    let script = fs::read_to_string(&program).unwrap().replace("CJIN_COUNT 0", "CJIN_COUNT 1");
    fs::write(&program, script).unwrap();
    let value = fixture.run(&["prove", "--record"], 4);
    assert!(value["refusal"].as_str().unwrap().contains("incomplete pytest listing"));
    assert!(!fixture.store().is_recorded(&cjin_evaluator::platform()).unwrap());
}

#[test]
fn recording_workers_keep_separate_homes_temporary_folders_and_scan_files() {
    let fixture = Fixture::new();
    fixture.pytest(6, r#"import os
    for directory in [os.environ['HOME'], os.environ['TMPDIR']]:
        with open(os.path.join(directory, 'owned'), 'x') as f:
            f.write(sys.argv[-1])"#);
    let record = |jobs: &str| {
        let state = Fixture::new();
        let out = fixture.command().env("CJIN_RECORD_JOBS", jobs).env("CJIN_STATE_DIR", &state.0)
            .args(["prove", "--record", "--json"]).output().unwrap();
        assert!(out.status.success(), "{out:?}");
        let report: Value = serde_json::from_slice(&out.stdout).unwrap();
        assert_eq!(report["ran"], 6);
        let proof = fixture.command().env("CJIN_STATE_DIR", &state.0).args(["prove", "--json"]).output().unwrap();
        assert!(proof.status.success(), "{proof:?}");
        assert_eq!(serde_json::from_slice::<Value>(&proof.stdout).unwrap()["answered"], 6);
        let saved = state.store().all_registrations().unwrap();
        (saved.latest_key, saved.by_test)
    };
    assert_eq!(record("1"), record("3"));
}

#[test]
fn invalid_recording_width_is_rejected_only_when_recording() {
    let fixture = Fixture::new();
    fixture.run(&["prove", "--record"], 0);
    for record in [false, true] {
        let mut cmd = fixture.command();
        cmd.env("CJIN_RECORD_JOBS", "0").arg("prove");
        if record { cmd.arg("--record"); }
        let out = cmd.output().unwrap();
        assert_eq!(out.status.code(), Some(if record { 4 } else { 0 }));
        assert_eq!(String::from_utf8_lossy(&out.stderr).contains("CJIN_RECORD_JOBS"), record);
    }
}

#[test]
fn recording_without_a_worker_setting_gives_each_test_exclusive_use() {
    let fixture = Fixture::new();
    let marker = fixture.0.join("occupied");
    fixture.pytest(6, &format!(r#"import os, atexit
    os.mkdir({marker:?})
    atexit.register(os.rmdir, {marker:?})"#));
    let out = fixture.command().env_remove("CJIN_RECORD_JOBS")
        .args(["prove", "--record", "--json"]).output().unwrap();
    assert!(out.status.success(), "{out:?}");
    assert_eq!(serde_json::from_slice::<Value>(&out.stdout).unwrap()["ran"], 6);
}

#[cfg(target_os = "macos")]
#[test]
fn accepted_utilities_run_before_copying_in_collection_and_in_a_clean_child() {
    let fixture = Fixture::new();
    fixture.pytest(1, "pass");
    let program = fixture.0.join("runner");
    // ps accepts -L to list keywords. It reads "help" as options ending in -p without a pid.
    // The sandbox can deny ps itself. execve records the requested image even then.
    // A copy failure would instead refuse the trace and leave no registration.
    let launches = r#"import subprocess
attempt = """
import os, sys
tool = sys.argv[1]
try:
    os.execve(tool, sys.argv[1:], os.environ)
except PermissionError:
    if tool != '/bin/ps':
        raise
    print('ps denied')
"""
for args in [['/bin/ps', '-L'], ['/bin/launchctl', 'help'], ['/usr/bin/true']]:
    child = subprocess.run([sys.executable, '-c', attempt, *args], env={}, check=True, stdout=subprocess.PIPE)
    if args[0] == '/bin/ps' and child.stdout != b'ps denied\n':
        assert b'pid' in child.stdout.split(), child.stdout
    if args[0] == '/bin/launchctl':
        assert b'launchctl' in child.stdout, child.stdout"#;
    let script = fs::read_to_string(&program).unwrap()
        .replace("elif \"--collect-only\" in sys.argv:", &format!(
            "    sys.exit(0)\n{launches}\nif \"--collect-only\" in sys.argv:"
        ));
    fs::write(&program, script).unwrap();
    let result = fixture.run(&["prove", "--record"], 0);
    assert_eq!(result["ran"], 1);
    let db = fixture.store();
    let listings = db.inventories_of("p:sample").unwrap();
    let saved = db.all_registrations().unwrap();
    let test = "p:sample.py::test_1";
    for rows in [&listings[0].rows, &saved.by_test[test][&saved.latest_key[test]]] {
        for tool in ["/bin/ps", "/bin/launchctl", "/usr/bin/true"] {
            assert!(rows.iter().any(|r| r.kind == cjin_rows::OUT && r.name == tool), "{tool}: {rows:?}");
        }
    }
}
