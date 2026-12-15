// codechi:test rit
//! Run more than one source or trace through the real proof command.
use super::*;
use cjin_store::{Inventories, RegistrationIndex};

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
    let report = fixture.run(&["prove"], 3);
    assert_eq!(report["ran"], 1);
    assert_eq!(report["remaining"], 1);
    assert_eq!(report["tests"][1]["test"], "p:integration.py::test_launch");
    let message = report["refusal"].as_str().unwrap();
    for part in ["integration", "/usr/bin/log", "entitlements"] {
        assert!(message.contains(part), "{message}");
    }
    assert_eq!(report["tests"][1]["why"][0], message);
    let db = fixture.store();
    assert!(db.inventories_of("p:integration").unwrap().is_empty());
    assert_eq!(db.registrations_index().unwrap().len(), 1);
    drop(db);
    fs::write(&program, original.replace("sample.py", "{sys.argv[-1]}.py")).unwrap();
    assert_eq!(fixture.run(&["prove"], 0)["remaining"], 0);
}

#[test]
fn unknown_listing_size_is_refused() {
    let fixture = Fixture::new();
    fixture.pytest(0, "pass");
    let program = fixture.0.join("runner");
    let script = fs::read_to_string(&program).unwrap().replace("CJIN_COUNT 0", "CJIN_COUNT 1");
    fs::write(&program, script).unwrap();
    let value = fixture.run(&["prove"], 4);
    assert!(value["refusal"].as_str().unwrap().contains("incomplete pytest listing"));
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
    let result = fixture.run(&["prove"], 0);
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
