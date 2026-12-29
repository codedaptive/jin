// codechi:test zut
use super::key_times;
use crate::support::predicates::values;
use ccsrv_db::persistence_kit::StorageRow;
use cjin_store::RecordTime::{At, Unreadable};
use std::collections::HashMap;

#[test]
fn times_of_observed_keys() {
    let obs = |time, forgotten| StorageRow::new(values(&[("key", "k")], &[("time", time), ("forgotten", forgotten)]));
    for (case, observations, expected) in [
        ("newest forgotten", vec![obs(10, 0), obs(30, 1)], Some(At(10))),
        ("all forgotten", vec![obs(30, 1)], None),
        ("unreadable", vec![StorageRow::new(values(&[("key", "k"), ("time", "never")], &[]))], Some(Unreadable)),
    ] {
        assert_eq!(key_times(&observations), HashMap::from([("k".into(), expected)]), "{case}");
    }
}
