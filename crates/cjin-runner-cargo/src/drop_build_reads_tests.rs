use crate::{call_store::fixture::with_reads, listing_build::ListingBuild, read_save::ReadSave};
use cjin_runner::Runner;

#[test]
fn faults_left_discards_only_unsettled_batches_and_changes() {
    with_reads(Ok(None), |cargo| {
        let store = cargo.reads.unwrap();
        let batch = ListingBuild {
            reads: vec![
                ReadSave::Held { unit: "a".into(), artifact: "1".into(), rows: vec![], readers: [("f".into(), "p".into())].into() },
                ReadSave::Kept { unit: "b".into(), artifact: "1".into(), rows: vec![] },
            ], ..Default::default()
        };
        batch.stage(cargo, store, (&["unlisted".into()], true), None);
        cargo.store.hold_build_reads("a", "2", &[], Default::default());
        let changed = ListingBuild { changed: Some("file".into()), ..Default::default() };
        changed.stage(cargo, store, (&["root".into()], false), Some(&String::from("failed").into()));
        assert_eq!(cargo.build_changes.lock().unwrap()["root"].1, "file");
        assert!(cargo.store.held_readers("a", "1").is_some());
        assert_eq!(cargo.store.build_reads(store, "b", "1"), Some(vec![]));
        assert!(cargo.faults_left().is_empty());
        assert!(cargo.build_changes.lock().unwrap().is_empty());
        assert!(cargo.listing_builds.lock().unwrap().is_empty());
        assert_eq!(cargo.store.held_readers("a", "1"), None);
        assert_eq!(cargo.store.build_reads(store, "a", "1"), None);
        assert_eq!(cargo.store.build_reads(store, "b", "1"), None);
        assert_eq!(cargo.store.build_reads(store, "a", "2"), Some(vec![]));
    });
}
