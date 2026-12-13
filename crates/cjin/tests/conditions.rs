use std::process::Command;
#[test]
fn usage_and_missing_reason_have_distinct_exits() {
    // Use the release under acceptance when supplied. Cargo may replace its debug executable during a proof.
    let binary = std::env::var_os("CJIN_BIN").unwrap_or_else(|| env!("CARGO_BIN_EXE_cjin").into());
    let help = Command::new(&binary).arg("--help").output().unwrap();
    assert!(help.status.success());
    assert!(String::from_utf8_lossy(&help.stdout).contains("tests-for"));
    let bad = Command::new(&binary).args(["prove", "--tool-changed"]).output().unwrap();
    assert_eq!(bad.status.code(), Some(3));
    assert!(String::from_utf8_lossy(&bad.stderr).contains("--because"));
}
