// codechi:test zit
use cjin_cases::ToolFault;
use cjin_evaluator::Evaluator;
use cjin_rows::RowSource;
use std::ffi::OsStr;
use std::fs;

#[test]
fn outside_home_faults_and_files() {
    let cases = [
        ("missing home with absolute file", None, true, false, true, true),
        ("empty home", Some(""), true, false, false, true),
        ("relative home", Some("rel/h"), true, false, false, true),
        ("no home needed", None, false, true, true, false),
        ("absolute home", Some("valid"), true, false, false, false),
    ];
    let mut failures = Vec::new();
    for (label, home_value, tilde, relative, absolute, faulted) in cases {
        let tmp = tempfile::tempdir().unwrap();
        let outside = tempfile::tempdir().unwrap();
        let home_dir = tempfile::tempdir().unwrap();
        let top = tmp.path().canonicalize().unwrap();
        let outside = outside.path().canonicalize().unwrap();
        let home_dir = home_dir.path().canonicalize().unwrap();
        fs::create_dir(top.join("ext")).unwrap();
        fs::write(top.join("ext/a.bin"), b"relative").unwrap();
        fs::write(top.join("x"), b"not the home file").unwrap();
        fs::write(outside.join("file.bin"), b"absolute").unwrap();
        fs::write(home_dir.join("x"), b"home").unwrap();

        let home = match home_value {
            Some("valid") => Some(home_dir.as_os_str()),
            Some(value) => Some(OsStr::new(value)),
            None => None,
        };
        let mut entries = Vec::new();
        let mut expected_files = Vec::new();
        if tilde {
            entries.push("~/x".to_owned());
            if !faulted {
                expected_files.push(home_dir.join("x").to_string_lossy().into_owned());
            }
        }
        if relative {
            entries.push("ext".to_owned());
            expected_files.push(top.join("ext/a.bin").to_string_lossy().into_owned());
        }
        if absolute {
            let file = outside.join("file.bin").to_string_lossy().into_owned();
            entries.push(file.clone());
            expected_files.push(file);
        }
        expected_files.sort();
        let expected_fault = faulted.then(|| {
            let (fault, cause) = ToolFault::no_home("~/x");
            fault.error(&cause)
        });
        let evaluator = Evaluator::new(&top).with_outside(&entries, home);
        let fault = evaluator.outside_fault();
        let files = evaluator.outside_files();
        if fault != expected_fault {
            failures.push(format!("{label}: expected fault {expected_fault:?}, got {fault:?}"));
        }
        if let Some(text) = fault {
            let reason = ToolFault::from_text(&text).map(|f| f.reason);
            if reason.as_deref() != Some("no-home") {
                failures.push(format!("{label}: expected reason no-home, got {reason:?}"));
            }
        }
        if files != expected_files {
            failures.push(format!("{label}: expected files {expected_files:?}, got {files:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
