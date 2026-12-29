// codechi:test zut
use super::build_writes;
use cjin_tracer::Process;
use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

#[test]
fn an_unresolvable_write_does_not_fault_and_is_recorded_under_its_partial_name() {
    let unresolvable = PathBuf::from("/nonexistent-unreadable-cargo/target/bad\0name");
    let missing = PathBuf::from("/nonexistent-unreadable-cargo/target/kept");
    let partial = PathBuf::from("partial/name");
    let writer = Process {
        writes: [unresolvable.clone(), missing.clone(), partial.clone()].into(), ..Default::default()
    };
    let marker = Process { unresolved: [partial.clone()].into(), ..Default::default() };

    let written = build_writes(&BTreeMap::from([(1, writer), (2, marker)]));

    assert_eq!(written, BTreeSet::from([unresolvable, missing, partial]));
}
