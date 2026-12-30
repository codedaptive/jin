// codechi:test zut
use super::{failed_collection, Discovery, ListingError};
use cjin_rows::{Row, WT};

#[test]
fn only_reliable_collection_failures_keep_reads() {
    let rows = vec![Row::new(WT, "test_main.py", "tracked")];
    for (unreliable, expected) in [
        (false, ListingError::Failed { message: "1:error".into(), reads: rows.clone() }),
        (true, ListingError::Fatal("1:error".into())),
    ] {
        let result = failed_collection("1:error".into(), &[], unreliable, || {
            Ok(Discovery { rows: rows.clone(), ..Default::default() })
        });
        assert_eq!(result.err(), Some(expected), "unreliable={unreliable}");
    }
}

#[test]
fn untracked_read_refuses_collection_before_keep() {
    let result = failed_collection("1:error".into(), &["local.py".into()], false, || {
        panic!("untracked collection reached keep")
    });
    assert!(matches!(result, Err(ListingError::Fatal(detail)) if detail.contains("local.py")));
}
