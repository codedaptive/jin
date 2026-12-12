use std::fs;
use std::process;

use serde_json::json;
use tempfile::TempDir;

use crate::directory::test_receipt;
use crate::receipt::{RunScope, Verdict};

use super::{open_store, publish_fixture};

/// A pid no process has: the largest a pid can be.
const DEAD_PID: i32 = i32::MAX;

#[test]
fn the_store_and_its_parts_are_made_with_a_gitignore_holding_star() {
    let repo = TempDir::new().unwrap();
    open_store(repo.path()).unwrap();
    let base = repo.path().join(".jin");
    assert_eq!(fs::read_to_string(base.join(".gitignore")).unwrap(), "*\n");
    for part in ["tmp", "receipts", "logs", "results", "digests", "marks", "queue"] {
        assert!(base.join(part).is_dir(), "{part}");
    }
    assert!(base.join("index.json").is_file());
}

#[test]
fn opening_empties_tmp_of_leftovers_and_keeps_a_live_writers_file() {
    let repo = TempDir::new().unwrap();
    let tmp = repo.path().join(".jin/tmp");
    fs::create_dir_all(tmp.join("leftover-folder")).unwrap();
    fs::write(tmp.join("stray"), b"x").unwrap();
    fs::write(tmp.join("partial.json"), b"{\"id\":").unwrap();
    fs::write(tmp.join(format!("{DEAD_PID}-0.part")), b"dead writer").unwrap();
    let live = tmp.join(format!("{}-0.part", process::id()));
    fs::write(&live, b"live writer").unwrap();
    open_store(repo.path()).unwrap();
    let left: Vec<_> = fs::read_dir(&tmp).unwrap().map(|entry| entry.unwrap().path()).collect();
    assert_eq!(left, vec![live]);
}

#[test]
fn a_receipt_added_to_the_directory_is_seen_on_the_next_open() {
    let repo = TempDir::new().unwrap();
    assert!(open_store(repo.path()).unwrap().receipts("unit").is_empty());
    let (sealed, _) = test_receipt("unit", "linux-x86_64", 1, Verdict::Proven, &["a"]);
    let folder = repo.path().join("validation/jin/unit");
    fs::create_dir_all(&folder).unwrap();
    fs::write(folder.join(format!("{}.json", sealed.receipt.id)), &sealed.text).unwrap();
    let receipts = open_store(repo.path()).unwrap().receipts("unit");
    assert_eq!(receipts.len(), 1);
    assert_eq!(receipts[0].receipt, sealed.receipt);
    assert!(receipts[0].in_directory);
}

#[test]
fn a_saved_index_is_used_until_it_is_deleted() {
    let repo = TempDir::new().unwrap();
    open_store(repo.path()).unwrap();
    let (sealed, _) = test_receipt("unit", "linux-x86_64", 1, Verdict::Proven, &["a"]);
    let folder = repo.path().join(".jin/receipts/unit");
    fs::create_dir_all(&folder).unwrap();
    fs::write(folder.join(format!("{}.json", sealed.receipt.id)), &sealed.text).unwrap();
    assert!(open_store(repo.path()).unwrap().receipts("unit").is_empty());
    fs::remove_file(repo.path().join(".jin/index.json")).unwrap();
    assert_eq!(open_store(repo.path()).unwrap().receipts("unit").len(), 1);
}

#[test]
fn deleting_the_store_gives_the_same_shared_receipts_and_loses_the_log() {
    let repo = TempDir::new().unwrap();
    let (sealed, names) = test_receipt("unit", "linux-x86_64", 1, Verdict::Proven, &["a"]);
    let mut store = open_store(repo.path()).unwrap();
    let (sealed, _) =
        publish_fixture(&mut store, &sealed, &names, RunScope::Whole, b"the log", &json!({"a": "passed"})).unwrap();
    let before = store.receipts("unit");
    drop(store);
    fs::remove_dir_all(repo.path().join(".jin")).unwrap();
    let after = open_store(repo.path()).unwrap().receipts("unit");
    assert_eq!(after, before);
    assert!(after[0].in_directory);
    assert!(!repo.path().join(format!(".jin/logs/{}.log", sealed.receipt.id)).exists());
}
