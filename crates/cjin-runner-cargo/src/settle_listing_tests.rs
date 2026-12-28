use crate::{call_store::fixture::with_reads, listing_build::ListingBuild, read_save::ReadSave};
use cjin_runner::ListingError;

fn settlement_case(error: ListingError, refused: bool, listed: bool, unread: bool, kept: bool) {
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
        cargo.settle_listing("r", &Err(error), refused);
        assert_eq!(cargo.store.build_reads(store, "u", "a").is_some(), kept);
    });
}

macro_rules! settlement_rows {
    ($($name:ident => ($error:expr, $refused:expr, $listed:expr, $unread:expr, $kept:expr)),+ $(,)?) => {$ (
        #[test]
        fn $name() { settlement_case($error, $refused, $listed, $unread, $kept); }
    )+};
}
settlement_rows! {
    failed_list => (ListingError::Fatal("failed".into()), false, true, false, false),
    failed_build => (ListingError::Fatal("1:failed".into()), false, false, false, true),
    refused_build => (ListingError::Fatal("1:failed".into()), true, false, false, false),
    traced_failed_build => (ListingError::Failed { message: "1:failed".into(), reads: vec![] }, false, false, false, true),
    refused_traced_build => (ListingError::Failed { message: "1:failed".into(), reads: vec![] }, true, false, false, false),
    tracer_pending => (ListingError::Pending { message: "missing harness".into(), tracer_fault: true, tests: vec![],
        changed: None, fault: None, stop: None }, false, false, false, false),
    plain_pending => (ListingError::Pending { message: "build failed".into(), tracer_fault: false, tests: vec![],
        changed: None, fault: None, stop: None }, false, false, false, true),
    unread_plain_pending => (ListingError::Pending { message: "build failed".into(), tracer_fault: false, tests: vec![],
        changed: None, fault: None, stop: None }, false, false, true, false),
}
