use std::fs;

use tempfile::TempDir;

use super::write_run_log;

#[test]
fn a_second_run_replaces_its_platform_line_and_keeps_another_platforms() {
    let root = TempDir::new().unwrap();
    let tmp = root.path().join(".jin/tmp");
    write_run_log(root.path(), &tmp, "unit", "T1 linux-x86_64 failed first").unwrap();
    write_run_log(root.path(), &tmp, "unit", "T1 macos-aarch64 proven other").unwrap();
    write_run_log(root.path(), &tmp, "unit", "T2 linux-x86_64 proven second").unwrap();
    assert_eq!(
        fs::read_to_string(root.path().join("validation/jin/unit/runs.log")).unwrap(),
        "T2 linux-x86_64 proven second\nT1 macos-aarch64 proven other\n"
    );
}

#[test]
fn a_runs_log_that_is_not_utf8_is_refused_and_left_as_it_was() {
    let root = TempDir::new().unwrap();
    let tmp = root.path().join(".jin/tmp");
    let log = root.path().join("validation/jin/unit/runs.log");
    fs::create_dir_all(log.parent().unwrap()).unwrap();
    let bytes = b"T1 macos-aarch64 proven \xff\xfe other\n";
    fs::write(&log, bytes).unwrap();
    let error = write_run_log(root.path(), &tmp, "unit", "T2 linux-x86_64 proven second").unwrap_err();
    assert_eq!(error.kind(), std::io::ErrorKind::InvalidData);
    assert_eq!(fs::read(&log).unwrap(), bytes);
}
