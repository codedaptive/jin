use crate::{call_store::fixture::with_reads, listing_build::ListingBuild, read_save::ReadSave, Cargo};
use cjin_rows::{Row, WatchMode, WT};
use cjin_runner::{BuildRecords, Discovery, ListingError, Runner};
use cjin_store::BuildReads;
use store_memory::Memory;

fn settlement_case(error: ListingError, listed: bool, unread: bool, untracked: bool, kept: bool) {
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
        if untracked {
            cargo.untracked_failed.lock().unwrap().insert("r".into());
        }
        cargo.settle_listing("r", &Err(error));
        assert_eq!(cargo.store.build_reads(store, "u", "a").is_some(), kept);
    });
}

macro_rules! settlement_rows {
    ($($name:ident => ($error:expr, $listed:expr, $unread:expr, $untracked:expr, $kept:expr)),+ $(,)?) => {$ (
        #[test]
        fn $name() { settlement_case($error, $listed, $unread, $untracked, $kept); }
    )+};
}
fn fatal_tool() -> ListingError {
    ListingError::FatalTool(cjin_runner::MetFault {
        fault: cjin_cases::ToolFault::new("no-temp-folder", "retry"),
        cause: "disk full".into(), met: std::time::Instant::now(),
    })
}

settlement_rows! {
    fatal_tool_listed => (fatal_tool(), true, false, false, false),
    fatal_tool_unmarked => (fatal_tool(), false, false, false, true),
    fatal_tool_unread => (fatal_tool(), false, true, false, false),
    fatal_tool_untracked => (fatal_tool(), false, false, true, false),
    failed_list => (ListingError::Fatal("failed".into()), true, false, false, false),
    unmarked_list_failure => (ListingError::Fatal("failed".into()), false, false, false, true),
    failed_build => (ListingError::Fatal("1:failed".into()), false, false, false, true),
    traced_failed_build => (ListingError::Failed { message: "1:failed".into(), reads: vec![] }, false, false, false, true),
    tracer_pending => (ListingError::Pending { message: "missing harness".into(), tracer_reason: Some("missing harness".into()), tests: vec![],
        unkept: None, faults: vec![], stop: None }, false, false, false, false),
    plain_pending => (ListingError::Pending { message: "build failed".into(), tracer_reason: None, tests: vec![],
        unkept: None, faults: vec![], stop: None }, false, false, false, true),
    unread_plain_pending => (ListingError::Pending { message: "build failed".into(), tracer_reason: None, tests: vec![],
        unkept: None, faults: vec![], stop: None }, false, true, false, false),
}

fn with_shared_build(mode: WatchMode, check: impl FnOnce(&Cargo<'_>, &Memory, Vec<Row>)) {
    with_reads(Ok(None), |base| {
        let store = Memory::default();
        let cargo = Cargo::new(base.ctx).with_build_reads(&store).with_watch_mode(mode);
        let rows = vec![Row::new(WT, "shared/src/lib.rs", "hash")];
        ListingBuild {
            reads: vec![ReadSave::Kept { unit: "shared".into(), artifact: "lib".into(), rows: rows.clone() }],
            written: vec![("shared".into(), vec!["out".into()])], ..Default::default()
        }.stage(&cargo, &store, (&["a".into(), "b".into()], true), None);
        check(&cargo, &store, rows);
    });
}

#[test]
fn shared_build_settles_with_each_kept_listing_when_files_are_watched() {
    with_shared_build(WatchMode::Files, |cargo, store, rows| {
        let kept = Ok(Discovery::default());
        cargo.settle_listing("b", &kept);
        cargo.settle_listing("a", &kept);
        let expected = BuildRecords {
            reads: vec![("shared".into(), "lib".into(), rows)],
            writes: vec![("shared".into(), vec!["out".into()])],
        };
        assert_eq!(cargo.take_listing_build_records("b"), expected);
        assert_eq!(cargo.take_listing_build_records("a"), expected);
        assert_eq!(store.build_reads("shared", "lib").unwrap(), None);
    });
}

#[test]
fn shared_build_is_saved_when_first_listing_is_rejected_and_watch_is_off() {
    with_shared_build(WatchMode::Off, |cargo, store, rows| {
        cargo.failed_lists.lock().unwrap().insert("a".into());
        cargo.settle_listing("a", &Err(ListingError::Fatal("failed".into())));
        assert_eq!(store.build_reads("shared", "lib").unwrap(), None);
        cargo.settle_listing("b", &Ok(Discovery::default()));
        assert_eq!(store.build_reads("shared", "lib").unwrap(), Some(rows));
        assert_eq!(store.build_writes("shared").unwrap(), Some(vec!["out".into()]));
    });
}

fn both_listings_rejected(mode: WatchMode) {
    with_shared_build(mode, |cargo, store, rows| {
        let rejected = Err(ListingError::Fatal("failed".into()));
        cargo.failed_lists.lock().unwrap().insert("a".into());
        cargo.settle_listing("a", &rejected);
        assert_eq!(cargo.store.build_reads(store, "shared", "lib"), Some(rows));
        assert_eq!(store.build_reads("shared", "lib").unwrap(), None);
        cargo.failed_lists.lock().unwrap().insert("b".into());
        cargo.settle_listing("b", &rejected);
        assert_eq!(cargo.store.build_reads(store, "shared", "lib"), None);
        assert_eq!(store.build_reads("shared", "lib").unwrap(), None);
        assert_eq!(store.build_writes("shared").unwrap(), None);
        assert_eq!(cargo.take_listing_build_records("a"), BuildRecords::default());
        assert_eq!(cargo.take_listing_build_records("b"), BuildRecords::default());
    });
}

#[test]
fn both_listings_rejected_with_files_watched() { both_listings_rejected(WatchMode::Files); }

#[test]
fn both_listings_rejected_with_watch_off() { both_listings_rejected(WatchMode::Off); }

#[test]
fn kept_listing_survives_faults_left_before_sibling_settles() {
    with_shared_build(WatchMode::Files, |cargo, store, rows| {
        cargo.settle_listing("a", &Ok(Discovery::default()));
        assert!(cargo.faults_left().is_empty());
        assert_eq!(cargo.store.build_reads(store, "shared", "lib"), Some(rows));
        assert_eq!(store.build_reads("shared", "lib").unwrap(), None);
    });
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
        let listed = Discovery { tests: vec!["r:sample::test".into()], ..Default::default() };
        cargo.settle_listing("r", &Ok(listed));
        assert_eq!(cargo.store.build_reads(store, "u", "a"), Some(rows));
    });
}
