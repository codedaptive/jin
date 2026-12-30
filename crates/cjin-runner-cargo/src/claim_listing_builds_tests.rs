use crate::{call_store::fixture::with_reads, listing_build::ListingBuild, read_save::ReadSave, Cargo};
use cjin_rows::WatchMode;
use cjin_runner::{BuildRecords, ListingError, Runner};
use cjin_store::BuildReads;
use store_memory::Memory;

fn ownership(mode: WatchMode, rejected: bool) {
    with_reads(Ok(None), |base| {
        let store = Memory::default();
        let cargo = Cargo::new(base.ctx).with_build_reads(&store).with_watch_mode(mode);
        let deferred = matches!(mode, WatchMode::Files | WatchMode::Directories);
        let kept = Err(ListingError::Failed { message: "failed".into(), reads: vec![] });
        ListingBuild {
            reads: vec![ReadSave::Kept { unit: "shared".into(), artifact: "lib".into(), rows: vec![] }],
            written: vec![("shared".into(), vec!["out".into()])], ..Default::default()
        }.stage(&cargo, &store, (&["a".into(), "b".into()], true), None);
        if deferred {
            cargo.keep_built_from("a", "a-harness", &[]);
            cargo.keep_built_from("b", "b-harness", &[]);
        }
        cargo.claim_listing_builds("unrelated");
        cargo.claim_listing_builds("b");
        if deferred {
            assert_eq!(cargo.take_listing_build_records("b"), BuildRecords::default());
            assert_eq!(cargo.take_listing_build_records("a"), BuildRecords {
                reads: vec![("built-from:a".into(), "a-harness".into(), vec![])], writes: vec![],
            });
            cargo.keep_built_from("a", "a-harness", &[]);
        }
        cargo.claim_listing_builds("a");
        assert_eq!(cargo.take_listing_build_records("a"), BuildRecords::default());
        cargo.settle_listing("a", &kept);
        let expected = BuildRecords {
            reads: vec![("shared".into(), "lib".into(), vec![])],
            writes: vec![("shared".into(), vec!["out".into()])],
        };
        if deferred {
            assert_eq!(cargo.take_listing_build_records("a"), expected);
            assert_eq!(store.build_writes("shared").unwrap(), None);
        } else {
            assert_eq!(cargo.take_listing_build_records("a"), BuildRecords::default());
            assert_eq!(store.build_writes("shared").unwrap(), Some(vec!["out".into()]));
        }
        if rejected {
            cargo.failed_lists.lock().unwrap().insert("b".into());
            cargo.settle_listing("b", &Err(ListingError::Fatal("failed".into())));
        } else {
            cargo.settle_listing("b", &kept);
        }
        let records = cargo.take_listing_build_records("b");
        if deferred && !rejected {
            assert_eq!(records, expected);
        } else {
            assert_eq!(records, BuildRecords::default());
        }
        if !deferred {
            assert_eq!(store.build_reads("shared", "lib").unwrap(), Some(vec![]));
            assert_eq!(store.build_writes("shared").unwrap(), Some(vec!["out".into()]));
        }
    });
}

#[test]
fn files_claims_keep_shared_build_for_both_listings() { ownership(WatchMode::Files, false); }
#[test]
fn directories_claims_preserve_first_kept_when_last_is_rejected() { ownership(WatchMode::Directories, true); }
#[test]
fn off_saves_shared_build_on_first_kept_listing() { ownership(WatchMode::Off, false); }
#[test]
fn legacy_keeps_shared_build_when_last_listing_is_rejected() { ownership(WatchMode::Legacy, true); }
