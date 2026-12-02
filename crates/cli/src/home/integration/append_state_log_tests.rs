use super::ScratchHome;
use crate::home::append_state_log;
use std::fs;

#[test]
fn creates_directories_and_writes_one_terminated_line() {
    let home = ScratchHome::new();
    append_state_log(Some(&home.0.join(".local/state/ccjin")), "savings.jsonl", "first");
    assert_eq!(
        fs::read_to_string(home.0.join(".local/state/ccjin/savings.jsonl")).unwrap(),
        "first\n"
    );
}

#[test]
fn appends_a_second_line_in_order() {
    let home = ScratchHome::new();
    append_state_log(Some(&home.0.join(".local/state/ccjin")), "savings.jsonl", "first");
    append_state_log(Some(&home.0.join(".local/state/ccjin")), "savings.jsonl", "second");
    assert_eq!(
        fs::read_to_string(home.0.join(".local/state/ccjin/savings.jsonl")).unwrap(),
        "first\nsecond\n"
    );
}

#[cfg(unix)]
#[test]
fn does_not_write_through_log_symlink() {
    use std::os::unix::fs::symlink;

    let home = ScratchHome::new();
    let dir = home.0.join(".local/state/ccjin");
    fs::create_dir_all(&dir).unwrap();
    let target = home.0.join("target");
    fs::write(&target, "keep this\n").unwrap();
    symlink(&target, dir.join("savings.jsonl")).unwrap();

    append_state_log(Some(&home.0.join(".local/state/ccjin")), "savings.jsonl", "must not reach target");
    assert_eq!(fs::read_to_string(target).unwrap(), "keep this\n");
}

#[test]
fn no_home_writes_nothing() {
    let log = std::path::Path::new(".local/state/ccjin/savings.jsonl");
    assert!(!log.exists(), "test requires no existing relative savings log");
    append_state_log(None, "savings.jsonl", "x");
    assert!(!log.exists(), "no home must not write a relative savings log");
}
