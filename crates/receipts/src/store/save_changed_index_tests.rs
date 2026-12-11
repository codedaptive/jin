use std::fs;

use tempfile::TempDir;

use crate::directory::test_receipt;
use crate::receipt::Verdict;

use super::layout::INDEX_FILE;
use super::{hold_index_lock, open_store, StoreIndex};

#[test]
fn updates_the_index_and_saves_it_only_when_held_and_an_entry_changed() {
    let repo = TempDir::new().unwrap();
    let mut store = open_store(repo.path()).unwrap();
    let index_file = store.base.join(INDEX_FILE);
    let folder = repo.path().join("validation/jin/unit");
    fs::create_dir_all(&folder).unwrap();
    let (one, _) = test_receipt("unit", "linux-x86_64", 1, Verdict::Proven, &["a"]);
    let (two, _) = test_receipt("unit", "linux-x86_64", 2, Verdict::Proven, &["b"]);
    let (id1, id2) = (one.receipt.id.clone(), two.receipt.id.clone());
    let ids = |index: &StoreIndex| index.receipts.iter().map(|it| it.receipt.id.clone()).collect::<Vec<_>>();

    // (row, receipt written first, lock held, index.json saved, ids in store.index)
    let rows = [
        ("held, entry changed", Some(&one), true, true, vec![id1.clone()]),
        ("held, nothing changed since", None, true, false, vec![id1.clone()]),
        ("not held, entry changed", Some(&two), false, false, vec![id1.clone(), id2.clone()]),
    ];
    for (row, written, held, saved, mut expected) in rows {
        expected.sort();
        if index_file.exists() {
            fs::remove_file(&index_file).unwrap();
        }
        if let Some(sealed) = written {
            fs::write(folder.join(format!("{}.json", sealed.receipt.id)), &sealed.text).unwrap();
        }
        let lock = held.then(|| hold_index_lock(&store.base).unwrap());
        store.save_changed_index(lock.as_ref());
        drop(lock);
        assert_eq!(index_file.exists(), saved, "{row}");
        if saved {
            let on_disk: StoreIndex = serde_json::from_slice(&fs::read(&index_file).unwrap()).unwrap();
            assert_eq!(ids(&on_disk), expected, "{row}");
        }
        let mut in_memory = ids(&store.index);
        in_memory.sort();
        assert_eq!(in_memory, expected, "{row}");
    }
}
