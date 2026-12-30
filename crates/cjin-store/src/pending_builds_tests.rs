use super::PendingBuilds;
use crate::{UnsettledBuildReads, UnsettledBuildWrites};
use cjin_rows::{Row, WT};
use std::time::{Duration, UNIX_EPOCH};

#[test]
fn copies_every_build_record_and_the_exact_run_end() {
    let ended_at = UNIX_EPOCH + Duration::from_nanos(2_000_000_100);
    let kept = {
        let (lib, bin) = (String::from("lib"), String::from("bin"));
        let rows = [Row::new(WT, "src/a.rs", "hash")];
        let files = [String::from("out.rs")];
        PendingBuilds::of(
            ended_at,
            &[
                UnsettledBuildReads { unit: "cargo:x", artifact: &lib, rows: &rows },
                UnsettledBuildReads { unit: "cargo:y", artifact: &bin, rows: &[] },
            ],
            &[
                UnsettledBuildWrites { unit: "cargo:x", files: &files },
                UnsettledBuildWrites { unit: "cargo:y", files: &[] },
            ],
        )
    };
    assert_eq!(kept.ended_at, ended_at);
    assert_eq!(kept.reads, [
        ("cargo:x".to_string(), "lib".to_string(), vec![Row::new(WT, "src/a.rs", "hash")]),
        ("cargo:y".to_string(), "bin".to_string(), vec![]),
    ]);
    assert_eq!(kept.writes, [
        ("cargo:x".to_string(), vec!["out.rs".to_string()]),
        ("cargo:y".to_string(), vec![]),
    ]);
}
