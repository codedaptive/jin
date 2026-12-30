// codechi:test zit
mod support;

use ccsrv_db::OpenMode::Write;
use cjin_receipt::{HeldTest, Receipt};
use cjin_rows::{Row, WT};
use cjin_store::{
    FileTime, History, Inventories, Observations, RecordTime, RunSettlement, SavedRun, Store,
    UnsettledBuildReads, UnsettledBuildWrites, UnsettledListing, UnsettledListingOutcome, UnsettledRun,
};
use cjin_store_db::{open_store, store_path};
use rusqlite::Connection;
use std::time::{Duration, UNIX_EPOCH};
use store_memory::Memory;
use support::{read, run, start};

fn receipt(test: &str, id: &str) -> Receipt {
    Receipt::new("repo".into(), "zut".into(), "code".into(), Default::default(), Default::default(),
        vec![HeldTest { test: test.into(), result: id.into(), outcome: "pass".into() }], vec![]).unwrap()
}

fn batch<'a>(runs: &'a [SavedRun<'a>], seconds: u64, files: &'a [FileTime<'a>],
    replaced: &'a [(String, Vec<String>)], kept: &'a [String], tools: &'a [(String, String)]) -> UnsettledRun<'a> {
    UnsettledRun { runs, ended_at: UNIX_EPOCH + Duration::from_secs(seconds), runner: "cargo", root: "crates/example",
        tools, files, replaced, kept, build_reads: &[], build_writes: &[] }
}

fn results<S: Store + RunSettlement>(open: impl Fn() -> S) {
    let writer = open();
    let reader = open();
    let old = reader.save_run(&run("key", "pass", &[]), &[]).unwrap();
    let old_receipt = reader.save_receipt(&receipt("a", &old)).unwrap();
    writer.start_call(&start(123, 1000, "/repo")).unwrap();
    let rows = [Row::new(WT, "src/a.rs", "hash")];
    let files = [FileTime { source: "cargo:crates/example", file: "tests/a.rs", duration_ms: 813 }];
    let replaced = [("a".into(), vec!["key".into()])];
    let tools = [("rustc".into(), "1.82".into())];
    let kept = [old.clone()];
    let first = writer.save_runs_unsettled(batch(&[
        SavedRun { rows: &rows, output: "new output", ..run("key", "pass", &[]) },
        SavedRun { test: "b", ..run("b-key", "pass", &[]) },
    ], 1_800_000_001, &files, &replaced, &kept, &tools)).unwrap().result_ids;
    let withdrawn = writer.save_runs_unsettled(batch(&[
        SavedRun { test: "c", ..run("c-key", "pass", &[]) },
        SavedRun { test: "d", ..run("d-key", "pass", &[]) },
    ], 1_800_000_002, &[], &[], &[], &tools)).unwrap();
    let last = writer.save_runs_unsettled(batch(&[
        SavedRun { test: "e", ..run("e-key", "pass", &[]) },
    ], 1_800_000_003, &[], &[], &[], &tools)).unwrap().result_ids;
    assert_eq!((first.len(), withdrawn.result_ids.len(), last.len()), (2, 2, 1));
    let names: Vec<String> = ["a", "b", "c", "d", "e"].into_iter().map(str::to_string).collect();
    let observed = reader.observations_of(&names).unwrap();
    assert_eq!(observed.len(), 1);
    assert_eq!(read(&observed[&("a".into(), "key".into())])[0].id, old);
    let registered = reader.registrations_of(&names).unwrap();
    assert_eq!(registered.by_test.len(), 1);
    assert!(!registered.by_test.contains_key("b"));
    assert!(reader.file_times_of(&[("cargo:crates/example".into(), "tests/a.rs".into())]).unwrap().is_empty());
    assert!(reader.receipt(&old_receipt).unwrap().is_some());
    for (name, id) in [("a", &first[0]), ("b", &first[1]), ("c", &withdrawn.result_ids[0]), ("d", &withdrawn.result_ids[1]), ("e", &last[0])] {
        assert!(reader.observation_of(id).unwrap().is_none(), "{name}");
        assert!(reader.save_receipt(&receipt(name, id)).is_err(), "{name}");
    }
    writer.withdraw_run(&withdrawn.id).unwrap();
    writer.settle_call().unwrap();
    let reopened = open();
    let observed = reopened.observations_of(&names).unwrap();
    assert_eq!(observed.len(), 3);
    for (name, key, id, time) in [("a", "key", &first[0], 1_800_000_001_000),
        ("b", "b-key", &first[1], 1_800_000_001_000), ("e", "e-key", &last[0], 1_800_000_003_000)] {
        let entries = read(&observed[&(name.into(), key.into())]);
        let entry = entries.iter().find(|entry| &entry.id == id).unwrap();
        assert_eq!(entry.time, RecordTime::At(time), "{name}");
        assert_eq!(entry.cjin.as_deref(), Some("cjin test build"), "{name}");
        assert_eq!(reopened.observation_of(id).unwrap().unwrap().time, RecordTime::At(time), "{name}");
        assert!(reopened.save_receipt(&receipt(name, id)).is_ok(), "{name}");
    }
    assert_eq!(reopened.observation_of(&old).unwrap().unwrap().id, old);
    assert_eq!(reopened.rows_of("a", "key").unwrap(), rows);
    assert_eq!(reopened.output_for(&first[0]).unwrap().as_deref(), Some("new output"));
    assert_eq!(reopened.file_times_of(&[("cargo:crates/example".into(), "tests/a.rs".into())]).unwrap()
        .get(&("cargo:crates/example".into(), "tests/a.rs".into())), Some(&813));
    for (name, id) in [("c", &withdrawn.result_ids[0]), ("d", &withdrawn.result_ids[1])] {
        assert!(reopened.observation_of(id).unwrap().is_none(), "{name}");
        assert!(reopened.save_receipt(&receipt(name, id)).is_err(), "{name}");
    }
}

fn early_end<S: Store + RunSettlement>(open: impl Fn() -> S, close: bool) {
    let reader = open();
    let old = reader.save_run(&run("old", "pass", &[]), &[]).unwrap();
    let old_receipt = receipt("a", &old);
    let old_receipt_id = reader.save_receipt(&old_receipt).unwrap();
    reader.save_inventory_needing("cargo:root", "key", &[], &["old".into()], &[], None, &[]).unwrap();
    let writer = open();
    writer.start_call(&start(123, 1000, "/repo")).unwrap();
    let replaced = [("a".into(), vec!["old".into()])];
    let ids = writer.save_runs_unsettled(batch(&[run("old", "fail", &[])], 1_800_000_001, &[], &replaced, &[], &[])).unwrap().result_ids;
    assert_eq!(reader.receipt(&old_receipt_id).unwrap(), Some(old_receipt.clone()));
    writer.save_listing_unsettled(UnsettledListing { source: "cargo:root", key: "key", rows: &[],
        ended_at: UNIX_EPOCH + Duration::from_secs(1_800_000_001),
        outcome: UnsettledListingOutcome::Failed { failure: "new failure" }, build_reads: &[], build_writes: &[] }).unwrap();
    if close { writer.close_call(None).unwrap(); }
    drop(writer);
    let reopened = open();
    assert!(reopened.observation_of(&old).unwrap().is_some());
    assert_eq!(reopened.receipt(&old_receipt_id).unwrap(), Some(old_receipt));
    assert!(reopened.observation_of(&ids[0]).unwrap().is_none());
    assert!(reopened.save_receipt(&receipt("a", &ids[0])).is_err());
    assert_eq!(reopened.registrations_of(&["a".into()]).unwrap().by_test["a"].len(), 1);
    let inventories = reopened.inventories_of("cargo:root").unwrap();
    assert_eq!(inventories.len(), 1);
    assert_eq!(inventories[0].tests, ["old"]);
    assert_eq!(inventories[0].failure, None);
    let ordinary = reopened.save_run(&run("ordinary", "pass", &[]), &[]).unwrap();
    assert!(reader.observation_of(&ordinary).unwrap().is_some());
}

fn listings<S: Store + RunSettlement>(open: impl Fn() -> S) {
    let writer = open();
    let reader = open();
    reader.save_inventory_needing("cargo:root", "key", &[], &["old".into()], &[], None, &[("old".into(), "old.rs".into())]).unwrap();
    writer.start_call(&start(123, 1000, "/repo")).unwrap();
    let rows = [Row::new(WT, "Cargo.toml", "v2")];
    let tests = ["new".into()];
    let ignored = ["ignored".into()];
    let files = [("new".into(), "new.rs".into())];
    let features = [("new".into(), "feature".into())].into();
    let kept = writer.save_listing_unsettled(UnsettledListing { source: "cargo:root", key: "key", rows: &rows,
        ended_at: UNIX_EPOCH + Duration::from_secs(1_800_000_001),
        outcome: UnsettledListingOutcome::Listed { tests: &tests, ignored: &ignored, needs_features: Some(&features), test_files: &files }, build_reads: &[], build_writes: &[] }).unwrap();
    let removed = writer.save_listing_unsettled(UnsettledListing { source: "cargo:other", key: "other", rows: &[],
        ended_at: UNIX_EPOCH + Duration::from_secs(1_800_000_002),
        outcome: UnsettledListingOutcome::Failed { failure: "listing failed" }, build_reads: &[], build_writes: &[] }).unwrap();
    let failed = writer.save_listing_unsettled(UnsettledListing { source: "cargo:failed", key: "failed", rows: &rows,
        ended_at: UNIX_EPOCH + Duration::from_secs(1_800_000_003),
        outcome: UnsettledListingOutcome::Failed { failure: "compiler failed" }, build_reads: &[], build_writes: &[] }).unwrap();
    assert_ne!(kept, removed);
    assert_ne!(failed, removed);
    let before = reader.inventories_of("cargo:root").unwrap();
    assert_eq!(before.len(), 1);
    assert_eq!(before[0].tests, ["old"]);
    assert_eq!(before[0].test_files, [("old".into(), "old.rs".into())]);
    assert!(reader.inventories_of("cargo:other").unwrap().is_empty());
    writer.withdraw_listing(&removed).unwrap();
    writer.settle_call().unwrap();
    let reopened = open();
    let after = reopened.inventories_of("cargo:root").unwrap();
    assert_eq!(after.len(), 1);
    assert_eq!(after[0].key, "key");
    assert_eq!(after[0].rows, rows);
    assert_eq!(after[0].tests, tests);
    assert_eq!(after[0].ignored, ignored);
    assert_eq!(after[0].needs_features.as_ref(), Some(&features));
    assert_eq!(after[0].failure, None);
    assert_eq!(after[0].test_files, files);
    assert!(reopened.inventories_of("cargo:other").unwrap().is_empty());
    let failed = reopened.inventories_of("cargo:failed").unwrap();
    assert_eq!(failed.len(), 1);
    assert_eq!(failed[0].key, "failed");
    assert_eq!(failed[0].rows, rows);
    assert!(failed[0].tests.is_empty());
    assert!(failed[0].ignored.is_empty());
    assert_eq!(failed[0].needs_features, None);
    assert_eq!(failed[0].failure.as_deref(), Some("compiler failed"));
    assert!(failed[0].test_files.is_empty());
}

macro_rules! damaged_listing {
    ($name:ident, $damage:literal) => {
        #[test]
        fn $name() {
            let dir = tempfile::tempdir().unwrap();
            let writer = open_store(dir.path(), "proof", "proof", Write).unwrap();
            writer.save_inventory_needing("cargo:root", "key", &[], &["old".into()], &[], None, &[]).unwrap();
            let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
            assert_eq!(sql.execute($damage, []).unwrap(), 1);
            writer.start_call(&start(123, 1000, "/repo")).unwrap();
            let rows = [Row::new(WT, "Cargo.toml", "new")];
            let tests = ["new".into()];
            writer.save_listing_unsettled(UnsettledListing { source: "cargo:root", key: "key", rows: &rows,
                ended_at: UNIX_EPOCH + Duration::from_secs(1_800_000_001),
                outcome: UnsettledListingOutcome::Listed { tests: &tests, ignored: &[], needs_features: None, test_files: &[] },
                build_reads: &[], build_writes: &[],
            }).unwrap();
            let ids = writer.save_runs_unsettled(batch(&[run("unrelated", "pass", &[])], 1_800_000_002, &[], &[], &[], &[])).unwrap().result_ids;
            writer.settle_call().unwrap();
            let reader = open_store(dir.path(), "proof", "proof", Write).unwrap();
            let listings = reader.inventories_of("cargo:root").unwrap();
            assert_eq!(listings.len(), 1);
            assert_eq!(listings[0].key, "key");
            assert_eq!(listings[0].rows, rows);
            assert_eq!(listings[0].tests, tests);
            assert_eq!(listings[0].failure, None);
            assert_eq!(reader.observation_of(&ids[0]).unwrap().unwrap().time, RecordTime::At(1_800_000_002_000));
            let time: i64 = sql.query_row("SELECT time FROM inventory WHERE source=?1 AND key=?2",
                ["cargo:root", "key"], |row| row.get(0)).unwrap();
            assert_eq!(time, 1_800_000_001_000);
        }
    };
}

damaged_listing!(damaged_listing_time_database,
    "UPDATE inventory SET time=x'ff' WHERE source='cargo:root' AND key='key'");
damaged_listing!(damaged_listing_tests_database,
    "UPDATE inventory SET tests=x'ff' WHERE source='cargo:root' AND key='key'");

#[derive(Clone, Copy)]
enum BuildSettlement {
    Both,
    WithdrawRun,
    WithdrawListing,
    Drop,
}

fn build_settlement<S: Store + RunSettlement>(open: impl Fn() -> S, settlement: BuildSettlement) {
    let reader = open();
    let old_rows = vec![Row::new(WT, "src/old.rs", "old-hash")];
    let old_files = vec!["target/old".to_string()];
    for unit in ["run", "listing"] {
        reader.save_build_reads(unit, "artifact", &old_rows).unwrap();
        reader.save_build_writes(unit, &old_files).unwrap();
    }

    let writer = open();
    writer.start_call(&start(123, 1000, "/repo")).unwrap();
    let run_rows = [Row::new(WT, "src/run.rs", "run-hash")];
    let listing_rows = [Row::new(WT, "src/listing.rs", "listing-hash")];
    let run_files = ["target/run".to_string()];
    let listing_files = ["target/listing".to_string()];
    let run_reads = [
        UnsettledBuildReads { unit: "run", artifact: "artifact", rows: &run_rows },
        UnsettledBuildReads { unit: "run-new", artifact: "artifact", rows: &run_rows },
    ];
    let run_writes = [
        UnsettledBuildWrites { unit: "run", files: &run_files },
        UnsettledBuildWrites { unit: "run-new", files: &run_files },
    ];
    let listing_reads = [
        UnsettledBuildReads { unit: "listing", artifact: "artifact", rows: &listing_rows },
        UnsettledBuildReads { unit: "listing-new", artifact: "artifact", rows: &listing_rows },
    ];
    let listing_writes = [
        UnsettledBuildWrites { unit: "listing", files: &listing_files },
        UnsettledBuildWrites { unit: "listing-new", files: &listing_files },
    ];
    let runs = [run("build-key", "pass", &[])];
    let mut pending_run = batch(&runs, 2_000_000_000, &[], &[], &[], &[]);
    pending_run.build_reads = &run_reads;
    pending_run.build_writes = &run_writes;
    let run_id = writer.save_runs_unsettled(pending_run).unwrap().id;
    let listing_id = writer.save_listing_unsettled(UnsettledListing {
        source: "cargo:build-listing", key: "key", rows: &[],
        ended_at: UNIX_EPOCH + Duration::from_secs(2_000_000_001),
        outcome: UnsettledListingOutcome::Failed { failure: "listing failed" },
        build_reads: &listing_reads, build_writes: &listing_writes,
    }).unwrap();

    for (unit, fresh) in [("run", "run-new"), ("listing", "listing-new")] {
        assert_eq!(reader.build_reads(unit, "artifact").unwrap(), Some(old_rows.clone()));
        assert_eq!(reader.build_writes(unit).unwrap(), Some(old_files.clone()));
        assert_eq!(reader.build_reads(fresh, "artifact").unwrap(), None);
        assert_eq!(reader.build_writes(fresh).unwrap(), None);
    }

    match settlement {
        BuildSettlement::Both => writer.settle_call().unwrap(),
        BuildSettlement::WithdrawRun => {
            writer.withdraw_run(&run_id).unwrap();
            writer.settle_call().unwrap();
        }
        BuildSettlement::WithdrawListing => {
            writer.withdraw_listing(&listing_id).unwrap();
            writer.settle_call().unwrap();
        }
        BuildSettlement::Drop => {}
    }
    drop(writer);
    let reopened = open();
    for (unit, fresh, rows, files, published) in [
        ("run", "run-new", run_rows.to_vec(), run_files.to_vec(),
            matches!(settlement, BuildSettlement::Both | BuildSettlement::WithdrawListing)),
        ("listing", "listing-new", listing_rows.to_vec(), listing_files.to_vec(),
            matches!(settlement, BuildSettlement::Both | BuildSettlement::WithdrawRun)),
    ] {
        assert_eq!(reopened.build_reads(unit, "artifact").unwrap(),
            Some(if published { rows.clone() } else { old_rows.clone() }), "{unit}");
        assert_eq!(reopened.build_writes(unit).unwrap(),
            Some(if published { files.clone() } else { old_files.clone() }), "{unit}");
        assert_eq!(reopened.build_reads(fresh, "artifact").unwrap(), published.then_some(rows), "{fresh}");
        assert_eq!(reopened.build_writes(fresh).unwrap(), published.then_some(files), "{fresh}");
    }
}

macro_rules! backends {
    ($memory:ident, $database:ident, $body:expr) => {
        #[test]
        fn $memory() {
            let memory = Memory::default();
            ($body)(|| memory.reopen().with_build(Some("cjin test build".into())));
        }
        #[test]
        fn $database() {
            let dir = tempfile::tempdir().unwrap();
            ($body)(|| open_store(dir.path(), "proof", "proof", Write).unwrap().with_build(Some("cjin test build".into())));
        }
    };
}

backends!(build_both_memory, build_both_database, |open| build_settlement(open, BuildSettlement::Both));
backends!(build_withdraw_run_memory, build_withdraw_run_database, |open| build_settlement(open, BuildSettlement::WithdrawRun));
backends!(build_withdraw_listing_memory, build_withdraw_listing_database, |open| build_settlement(open, BuildSettlement::WithdrawListing));
backends!(build_drop_memory, build_drop_database, |open| build_settlement(open, BuildSettlement::Drop));
backends!(results_memory, results_database, results);
backends!(listings_memory, listings_database, listings);
backends!(close_memory, close_database, |open| early_end(open, true));
backends!(drop_memory, drop_database, |open| early_end(open, false));
