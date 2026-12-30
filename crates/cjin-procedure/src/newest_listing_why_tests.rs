// codechi:test zut
use crate::declaration_free_code_tests::{Blobs, FREE, ORIGINAL, ZIT};
use crate::{newest_listing_why, ListingWhy};
use cjin_cases::RunnerConfig;
use cjin_repo::FileStates;
use cjin_rows::{Row, WT};
use cjin_store::{History, Inventories, LISTING_NOTE_KIND};
use std::path::Path;
use store_memory::Memory;

#[test]
fn listing_answer_uses_current_code_and_prefers_failure() {
    let states = FileStates([("a/test.py".into(), format!("{ZIT}+x"))].into());
    let runners = [RunnerConfig { name: "py".into(), kind: "pytest".into(), roots: vec!["a".into()], program: None }];
    let long = "x".repeat(20_000);
    let failed = Some(ListingWhy::Failed("boom".into()));
    for (label, inventory, clean, expected) in [
        ("failure behind newer clean", Some(("py:a", "1", "boom")), Some(ORIGINAL), failed.clone()),
        ("failure at different root code", Some(("py:a", "1", "boom")), Some("stale"), failed),
        ("different source", Some(("py:b", "1", "boom")), None, None),
        ("unbounded", Some(("py:a", "1", long.as_str())), None, Some(ListingWhy::Failed(long.clone()))),
        ("clean current", None, Some(ORIGINAL), Some(ListingWhy::Clean)),
        ("clean stale", None, Some("stale"), None),
        ("read changed", Some(("py:a", "2", "boom")), None, None),
        ("read changed behind clean", Some(("py:a", "2", "boom")), Some(ORIGINAL), Some(ListingWhy::Clean)),
        ("failure note alone", None, None, None),
    ] {
        let store = Memory::default();
        if let Some((source, hash, why)) = inventory {
            store.save_failed_inventory(source, "failure", &[Row::new(WT, "other.py", hash)], why).unwrap();
        }
        store.save_feedback(LISTING_NOTE_KIND, &["failed".into()], &format!("py:a\t{ORIGINAL}\tnote only")).unwrap();
        if let Some(code) = clean {
            store.save_feedback(LISTING_NOTE_KIND, &["clean".into()], &format!("py:a\t{code}\t")).unwrap();
        }
        let actual = newest_listing_why(&store, &Blobs::default(), Path::new("/missing-worktree"), &states,
            &runners, "py:a", &|row| if row.name == "other.py" { "1".into() } else { "-".into() });
        assert_eq!(actual, Ok(expected), "{label}");
    }
}

#[test]
fn listing_answer_uses_declaration_free_code() {
    let states = FileStates([("a/test.py".into(), format!("{ZIT}+x"))].into());
    let runners = [RunnerConfig { name: "py".into(), kind: "pytest".into(), roots: vec!["a".into()], program: None }];
    let store = Memory::default();
    store.save_feedback(LISTING_NOTE_KIND, &["old".into()], &format!("py:a\tprior\t\t{{\"a/test.py\":\"TestFile\"}}\t{FREE}")).unwrap();
    store.save_feedback(LISTING_NOTE_KIND, &["new".into()], "py:a\tunreadable:none\tfailed").unwrap();
    let answer = newest_listing_why(&store, &Blobs::default(), Path::new("/missing-worktree"), &states,
        &runners, "py:a", &|_| unreachable!());
    assert_eq!(answer, Ok(None));
}
