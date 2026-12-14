//! Run more than one source or trace through the real proof command.
use super::*;
use cjin_store::{Batches, Inventories, RegistrationIndex};

#[cfg(target_os = "macos")]
#[test]
fn entitled_launchctl_refuses_only_its_listing_and_can_be_retried() {
    let fixture = Fixture::new();
    fixture.pytest(1, "pass");
    let program = fixture.0.join("runner");
    let original = fs::read_to_string(&program).unwrap();
    let listing = original.replace("    for i in range", r#"    if sys.argv[-1] == 'integration':
        import subprocess
        try:
            subprocess.run(['/bin/launchctl', 'help'])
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
    for part in ["integration", "/bin/launchctl", "entitlements"] {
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
    let report = fixture.run(&["prove", "--record"], 0);
    assert_eq!(report["ran"], 6);
    assert_eq!(fixture.run(&["prove"], 0)["answered"], 6);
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
