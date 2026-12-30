use crate::{call_store::fixture::with_reads, listing_build::ListingBuild, read_save::ReadSave, Cargo};
use cjin_rows::WatchMode;
use cjin_runner::{BuildRecords, ListingError, Runner};
use cjin_store::BuildReads;
use store_memory::Memory;

fn ownership(mode: WatchMode, rejected: bool) {
    with_reads(Ok(None), |base| {
        let store = Memory::default();
        let cargo = Cargo::new(base.ctx).with_build_reads(&store).with_watch_mode(mode);
        let kept = Err(ListingError::Failed { message: "failed".into(), reads: vec![] });
        ListingBuild {
            reads: vec![ReadSave::Kept { unit: "shared".into(), artifact: "lib".into(), rows: vec![] }],
            written: vec![("shared".into(), vec!["out".into()])], ..Default::default()
        }.stage(&cargo, &store, (&["a".into(), "b".into()], true), None);
        cargo.claim_listing_builds("unrelated");
        cargo.claim_listing_builds("b");
        cargo.claim_listing_builds("a");
        cargo.settle_listing("a", &kept);
        assert_eq!(cargo.take_listing_build_records("a"), BuildRecords::default());
        assert_eq!(store.build_writes("shared").unwrap(), None);
        if rejected {
            cargo.failed_lists.lock().unwrap().insert("b".into());
            cargo.settle_listing("b", &Err(ListingError::Fatal("failed".into())));
        } else {
            cargo.settle_listing("b", &kept);
        }
        let records = cargo.take_listing_build_records("b");
        match (mode, rejected) {
            (_, true) => {
                assert_eq!(records, BuildRecords::default());
                assert_eq!(store.build_writes("shared").unwrap(), None);
                assert_eq!(cargo.store.build_reads(&store, "shared", "lib"), None);
            }
            (WatchMode::Off | WatchMode::Legacy, false) => {
                assert_eq!(records, BuildRecords::default());
                assert_eq!(store.build_writes("shared").unwrap(), Some(vec!["out".into()]));
            }
            (_, false) => {
                assert_eq!(store.build_writes("shared").unwrap(), None);
                assert_eq!(records, BuildRecords {
                    reads: vec![("shared".into(), "lib".into(), vec![])],
                    writes: vec![("shared".into(), vec!["out".into()])],
                });
            }
        }
        assert_eq!(cargo.take_listing_build_records("a"), BuildRecords::default());
    });
}

#[test]
fn first_attempt_owns_the_batch_when_the_other_finishes_first() { ownership(WatchMode::Files, false); }
#[test]
fn rejected_first_attempt_does_not_transfer_to_the_other_listing() { ownership(WatchMode::Directories, true); }
#[test]
fn off_waits_for_every_listing() { ownership(WatchMode::Off, false); }
#[test]
fn legacy_rejects_the_batch_if_the_last_listing_is_not_kept() { ownership(WatchMode::Legacy, true); }
