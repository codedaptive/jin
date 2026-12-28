// codechi:test zut
use crate::{call_store::fixture::with_reads, listing_build::ListingBuild, read_save::ReadSave};
use cjin_runner::ListingError;
use std::collections::BTreeSet;

#[test]
fn untracked_failure_names_each_file_once_and_discards_the_roots_build_reads() {
    with_reads(Ok(None), |cargo| {
        let store = cargo.reads.unwrap();
        ListingBuild {
            reads: vec![ReadSave::Kept { unit: "u".into(), artifact: "a".into(), rows: vec![] }],
            ..Default::default()
        }.stage(cargo, store, (&["r".into()], true), None);
        let error = cargo.untracked_failure("r", "1:list failed", &["a.txt".into(), "b.txt".into(), "a.txt".into()]);
        assert_eq!(error, ListingError::Fatal("1:list failed\n\
            a.txt was read by the Cargo build, and git does not track it.\n\
            b.txt was read by the Cargo build, and git does not track it.".into()));
        assert_eq!(*cargo.untracked_failed.lock().unwrap(), BTreeSet::from(["r".into()]));
        cargo.settle_listing("r", &Err(error), false);
        assert_eq!(cargo.store.build_reads(store, "u", "a"), None);
    });
}
