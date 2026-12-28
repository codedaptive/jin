use crate::{call_store::fixture::with_reads, listing_build::ListingBuild, read_save::ReadSave};
use cjin_runner::ListingError;

#[test]
fn settlement_drops_unkept_reads_and_keeps_failed_listings_regardless_of_prefix() {
    for (error, refused, kept) in [
        (ListingError::Fatal("failed".into()), false, true),
        (ListingError::Fatal("1:failed".into()), false, true),
        (ListingError::Fatal("1:failed".into()), true, false),
        (ListingError::Failed { message: "1:failed".into(), reads: vec![] }, false, true),
        (ListingError::Failed { message: "1:failed".into(), reads: vec![] }, true, false),
        (ListingError::Pending { message: "missing harness".into(), tracer_fault: true, tests: vec![],
            changed: None, fault: None, stop: None }, false, false),
    ] {
        with_reads(Ok(None), |cargo| {
            let store = cargo.reads.unwrap();
            let batch = ListingBuild {
                reads: vec![ReadSave::Kept { unit: "u".into(), artifact: "a".into(), rows: vec![] }],
                ..Default::default()
            };
            batch.stage(cargo, store, (&["r".into()], true), None);
            cargo.settle_listing("r", &Err(error), refused);
            assert_eq!(cargo.store.build_reads(store, "u", "a").is_some(), kept);
        });
    }
}
