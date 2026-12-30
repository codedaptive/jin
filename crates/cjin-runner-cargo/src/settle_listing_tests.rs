use crate::{call_store::fixture::with_reads, listing_build::ListingBuild, read_save::ReadSave};
use cjin_rows::{Row, WT};
use cjin_runner::{Discovery, ListingError};

fn settlement_case(error: ListingError, listed: bool, unread: bool, kept: bool) {
    with_reads(Ok(None), |cargo| {
        let store = cargo.reads.unwrap();
        let batch = ListingBuild {
            reads: vec![ReadSave::Kept { unit: "u".into(), artifact: "a".into(), rows: vec![] }],
            ..Default::default()
        };
        batch.stage(cargo, store, (&["r".into()], true), None);
        if listed {
            cargo.failed_lists.lock().unwrap().insert("r".into());
        }
        if unread {
            cargo.unread_builds.lock().unwrap().insert("r".into());
        }
        cargo.settle_listing("r", &Err(error));
        assert_eq!(cargo.store.build_reads(store, "u", "a").is_some(), kept);
    });
}

macro_rules! settlement_rows {
    ($($name:ident => ($error:expr, $listed:expr, $unread:expr, $kept:expr)),+ $(,)?) => {$ (
        #[test]
        fn $name() { settlement_case($error, $listed, $unread, $kept); }
    )+};
}
settlement_rows! {
    failed_list => (ListingError::Fatal("failed".into()), true, false, false),
    unmarked_list_failure => (ListingError::Fatal("failed".into()), false, false, true),
    failed_build => (ListingError::Fatal("1:failed".into()), false, false, true),
    traced_failed_build => (ListingError::Failed { message: "1:failed".into(), reads: vec![] }, false, false, true),
    tracer_pending => (ListingError::Pending { message: "missing harness".into(), tracer_reason: Some("missing harness".into()), tests: vec![],
        unkept: None, faults: vec![], stop: None }, false, false, false),
    plain_pending => (ListingError::Pending { message: "build failed".into(), tracer_reason: None, tests: vec![],
        unkept: None, faults: vec![], stop: None }, false, false, true),
    unread_plain_pending => (ListingError::Pending { message: "build failed".into(), tracer_reason: None, tests: vec![],
        unkept: None, faults: vec![], stop: None }, false, true, false),
}

#[test]
fn a_refused_listing_that_ended_whole_is_listed_and_its_reads_held() {
    with_reads(Err("store opened read-only, write refused: save_build_reads".into()), |cargo| {
        let store = cargo.reads.unwrap();
        let rows = vec![Row::new(WT, "sample/src/lib.rs", "hash")];
        let batch = ListingBuild {
            reads: vec![ReadSave::Kept { unit: "u".into(), artifact: "a".into(), rows: rows.clone() }],
            ..Default::default()
        };
        batch.stage(cargo, store, (&["r".into()], true), None);
        assert_eq!(cargo.store.build_reads(store, "other", "a"), None);
        let listed = Discovery { rows: vec![], tests: vec!["r:sample::test".into()], ignored: vec![], uncollected: vec![], roles: Default::default() };
        cargo.settle_listing("r", &Ok(listed));
        assert_eq!(cargo.store.build_reads(store, "u", "a"), Some(rows));
    });
}
