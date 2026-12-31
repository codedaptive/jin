// codechi:test zit
#![cfg(unix)]

mod common;

use cjin_ting::{NotReady, StopKind, Ting, TingError};
use std::fs;
use std::time::{Duration, Instant};

#[test]
fn a_stop_after_the_within_bound_answers_bound() {
    let dir = tempfile::tempdir().unwrap();
    let log = dir.path().join("calls");
    fs::write(&log, "").unwrap();
    let ting = common::scripted_ting(dir.path(), r#"
    echo "$*" >> "$DIR/calls"
    exit 9
"#);
    let deadline = Instant::now() - Duration::from_secs(1);
    cjin_runner::request_stop();
    let ting = ting.with_deadline(Some(deadline));
    let mut failed = Vec::new();
    for row in ["declared_all", "ready"] {
        if std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match row {
            "declared_all" => assert_eq!(
                ting.declared_all(&["x".into()], "", Instant::now() + Duration::from_secs(3600)),
                Err(TingError::NotReady(NotReady::Stopped(StopKind::Bound, common::BOUND.into(), None))),
                "{row}"
            ),
            "ready" => assert_eq!(ting.ready(), Err(NotReady::Stopped(StopKind::Bound, common::BOUND.into(), None)), "{row}"),
            _ => unreachable!(),
        })).is_err() {
            failed.push(row);
        }
    }
    assert_eq!(fs::read_to_string(log).unwrap(), "");
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
