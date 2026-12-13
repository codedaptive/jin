use std::process::Command;
#[test]
fn usage_and_missing_reason_have_distinct_exits() {
    let help = Command::new(env!("CARGO_BIN_EXE_cjin")).arg("--help").output().unwrap();
    assert!(help.status.success());
    assert!(String::from_utf8_lossy(&help.stdout).contains("tests-for"));
    let bad = Command::new(env!("CARGO_BIN_EXE_cjin")).args(["prove", "--tool-changed"]).output().unwrap();
    assert_eq!(bad.status.code(), Some(3));
    assert!(String::from_utf8_lossy(&bad.stderr).contains("--because"));
}
