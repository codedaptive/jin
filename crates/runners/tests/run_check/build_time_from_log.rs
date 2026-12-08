use super::support::{check, TempDir};
use checks::Kind;
use receipts::TimeAnswer;
use std::fs;

#[test]
fn build_time_from_log_reads_file_and_reports_observed_time() {
    let log = b"    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.52s\n\
    Finished test [unoptimized] target(s) in 1m 03s\n";
    let rows = [
        ("cargo file", Kind::Test, Some("cargo"), true, TimeAnswer::Measured(63.52)),
        ("missing file", Kind::Test, Some("cargo"), false, TimeAnswer::NotObserved),
        ("command", Kind::Command, None, true, TimeAnswer::NotObserved),
    ];
    for (label, kind, runner, exists, expected) in rows {
        let dir = TempDir::new();
        let path = dir.outside("output.log");
        if exists {
            fs::write(&path, log).unwrap();
        }
        let check = check(kind, runner, &["cargo", "test"]);
        let actual = runners::build_time_from_log(&check, &path);
        match (&actual, &expected) {
            (TimeAnswer::Measured(got), TimeAnswer::Measured(want)) => {
                assert!((got - want).abs() < 1e-9, "{label}: got {got}, want {want}");
            }
            _ => assert_eq!(actual, expected, "{label}"),
        }
        if exists {
            assert_eq!(actual, runners::build_time(&check, log), "{label}: bytes and file differ");
        }
    }
}
