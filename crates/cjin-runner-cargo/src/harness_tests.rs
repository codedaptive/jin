use super::Harness;
use crate::evidence_fixture::{evidence, RecordingRows};
use cjin_rows::Row;
use std::{path::PathBuf, sync::Arc, time::SystemTime};

#[path = "harness_stage_tests.rs"]
mod stage_tests;

#[test]
fn changed_since_forwards_the_harness_build_evidence() {
    let source = RecordingRows::default();
    let evidence = evidence("/repo/target/generated");
    let rows = vec![Row::new("wt", "src/lib.rs", "before")];
    let harness = Harness {
        copy: PathBuf::from("/repo/private/harness"),
        compiled: Some(rows.clone()),
        built: SystemTime::UNIX_EPOCH,
        evidence: Some(Arc::new(evidence.clone())),
    };
    assert_eq!(harness.changed_since(&source), None);
    assert_eq!(*source.calls.lock().unwrap(), vec![(rows, SystemTime::UNIX_EPOCH, Some(evidence))]);
}
