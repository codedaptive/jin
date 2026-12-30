use crate::{call_store::fixture::with_reads, listing_build::ListingBuild, read_save::ReadSave, Cargo};
use cjin_rows::{registration_key, Row, WatchMode};
use cjin_runner::{BuildRecords, Discovery, ListingError, Runner};
use cjin_store::BuildReads;
use store_memory::Memory;

#[test]
fn each_listing_gets_shared_records_and_only_its_own_harness_placement() {
    with_reads(Ok(None), |base| {
        let store = Memory::default();
        let cargo = Cargo::new(base.ctx).with_watch_mode(WatchMode::Files).with_build_reads(&store);
        let rows = vec![Row::new("wt", "a/src/lib.rs", "hash")];
        let key = registration_key(&rows);
        let shared = ListingBuild {
            reads: vec![ReadSave::Kept { unit: "shared".into(), artifact: "lib".into(), rows: rows.clone() }],
            ..Default::default()
        };
        shared.stage(&cargo, &store, (&["a".into(), "b".into()], true), None);
        cargo.keep_built_from("a", "unit/lib", &rows);
        cargo.keep_places("a", &[], &rows).unwrap();
        let listed = Ok(Discovery::default());
        cargo.settle_listing("a", &listed);
        assert_eq!(cargo.take_listing_build_records("b"), BuildRecords::default());
        assert_eq!(cargo.store.take_prebuilt("a", &Default::default()), BuildRecords::default());
        assert_eq!(cargo.take_listing_build_records("a"), BuildRecords {
            reads: vec![
                ("built-from:a".into(), "unit/lib".into(), rows.clone()),
                ("placed:a".into(), key.clone(), rows.clone()),
                ("placed:a".into(), "key".into(), vec![Row::new("key", &key, "")]),
                ("shared".into(), "lib".into(), rows.clone()),
            ], writes: vec![],
        });
        for (unit, artifact) in [("built-from:a", "unit/lib"), ("placed:a", &key[..]), ("placed:a", "key")] {
            assert_eq!(store.build_reads(unit, artifact).unwrap(), None);
            assert!(cargo.store.build_reads(&store, unit, artifact).is_some());
        }
        cargo.settle_listing("b", &listed);
        assert_eq!(cargo.take_listing_build_records("a"), BuildRecords::default());
        assert_eq!(store.build_reads("shared", "lib").unwrap(), None);
        assert_eq!(cargo.take_listing_build_records("b"), BuildRecords {
            reads: vec![("shared".into(), "lib".into(), rows)], writes: vec![],
        });
    });
}

#[test]
fn rejected_listing_drops_its_payload_but_kept_sibling_gets_shared_records() {
    with_reads(Ok(None), |base| {
        let store = Memory::default();
        let cargo = Cargo::new(base.ctx).with_build_reads(&store).with_watch_mode(WatchMode::Directories);
        ListingBuild {
            reads: vec![ReadSave::Kept { unit: "both".into(), artifact: "bin".into(), rows: vec![] }],
            ..Default::default()
        }.stage(&cargo, &store, (&["a".into(), "b".into()], true), None);
        cargo.keep_built_from("a", "bin/main", &[]);
        cargo.failed_lists.lock().unwrap().insert("a".into());
        cargo.settle_listing("a", &Err(ListingError::Fatal("failed".into())));
        cargo.settle_listing("b", &Err(ListingError::Failed { message: "failed".into(), reads: vec![] }));
        assert_eq!(cargo.take_listing_build_records("a"), BuildRecords::default());
        assert_eq!(cargo.take_listing_build_records("b"), BuildRecords {
            reads: vec![("both".into(), "bin".into(), vec![])], writes: vec![],
        });
        assert_eq!(store.build_reads("both", "bin").unwrap(), None);
    });
}
