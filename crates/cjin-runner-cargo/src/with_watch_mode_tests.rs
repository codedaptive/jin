use crate::{call_store::fixture::with_reads, listing_build::ListingBuild, read_save::ReadSave, Cargo};
use cjin_rows::{Row, WatchMode};
use cjin_runner::{BuildRecords, ListingError, Runner};
use cjin_store::BuildReads;
use store_memory::Memory;

fn check(mode: Option<WatchMode>, direct: bool) {
    with_reads(Ok(None), |base| {
        let store = Memory::default();
        let runner = Cargo::new(base.ctx).with_build_reads(&store);
        let cargo = match mode { Some(mode) => runner.with_watch_mode(mode), None => runner };
        let rows = vec![Row::new("wt", "src/main.rs", "source")];
        let files = vec!["target/tool".to_owned()];
        let batch = |unit: &str| ListingBuild {
            reads: vec![
                ReadSave::Kept { unit: unit.into(), artifact: "bin".into(), rows: rows.clone() },
                ReadSave::Held { unit: unit.into(), artifact: "held".into(), rows: rows.clone(),
                    readers: [("input".into(), "reader".into())].into() },
            ],
            written: vec![(unit.into(), files.clone())], ..Default::default()
        };
        let roots = ["app".to_string()];
        batch("listed").stage(&cargo, &store, (&roots, true), None);
        let ran = batch("run").stage(&cargo, &store, (&roots, false), None);
        cargo.settle_listing("app", &Err(ListingError::Failed { message: "failed".into(), reads: vec![] }));
        for (unit, records) in [("run", ran), ("listed", cargo.take_listing_build_records("app"))] {
            assert_eq!(store.build_reads(unit, "bin").unwrap(), direct.then(|| rows.clone()));
            assert_eq!(store.build_writes(unit).unwrap(), direct.then(|| files.clone()));
            assert_eq!(store.build_reads(unit, "held").unwrap(), None);
            assert_eq!(cargo.store.build_reads(&store, unit, "bin"), Some(rows.clone()));
            assert_eq!(cargo.store.build_writes(&store, unit), Some(files.clone()));
            assert_eq!(cargo.store.build_reads(&store, unit, "held"), Some(rows.clone()));
            assert_eq!(cargo.store.held_readers(unit, "held"), Some([("input".into(), "reader".into())].into()));
            assert_eq!(records, if direct { BuildRecords::default() } else { BuildRecords {
                reads: vec![(unit.into(), "bin".into(), rows.clone())], writes: vec![(unit.into(), files.clone())],
            }});
        }
        cargo.store.learn(&store, "case", &["dep/bin/tool".into()].into());
        assert_eq!(store.programs("case").unwrap(), std::collections::BTreeSet::from(["dep/bin/tool".to_string()]));
    });
}

#[test]
fn default_saves_directly() { check(None, true); }
#[test]
fn off_saves_directly() { check(Some(WatchMode::Off), true); }
#[test]
fn legacy_saves_directly() { check(Some(WatchMode::Legacy), true); }
#[test]
fn files_defers_without_listing_watcher() { check(Some(WatchMode::Files), false); }
#[test]
fn directories_defers_without_listing_watcher() { check(Some(WatchMode::Directories), false); }

fn blocked(reply: Result<Option<Vec<Row>>, String>) {
    let read_only = reply.is_ok();
    with_reads(reply, |base| {
        let store = base.reads.unwrap();
        let cargo = Cargo::new(base.ctx).with_build_reads(store).with_watch_mode(WatchMode::Files);
        let cargo = if read_only {
            cargo.read_only()
        } else {
            assert_eq!(cargo.store.build_reads(store, "probe", "bin"), None);
            cargo
        };
        let records = ListingBuild {
            reads: vec![ReadSave::Kept { unit: "u".into(), artifact: "bin".into(), rows: vec![] }],
            written: vec![("u".into(), vec![])], ..Default::default()
        }.stage(&cargo, store, (&["a".into()], false), None);
        assert_eq!(records, BuildRecords::default());
        assert_eq!(cargo.store.build_reads(store, "u", "bin"), Some(vec![]));
        assert_eq!(cargo.store.build_writes(store, "u"), Some(vec![]));
        assert_eq!(store.build_writes("u").unwrap(), None);
    });
}

#[test]
fn read_only_keeps_only_call_memory() { blocked(Ok(None)); }
#[test]
fn refusal_keeps_only_call_memory() { blocked(Err("store opened read-only, write refused: save_build_reads".into())); }
#[test]
fn fault_keeps_only_call_memory() { blocked(Err("read failed".into())); }
