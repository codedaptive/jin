use std::{fs, sync::mpsc, thread, time::Duration};

use receipts::{acquire_lock, current_platform, key_of, open_store, seal_receipt_built, Narrowing, RunScope, Store, Verdict};
use serde_json::json;
use tempfile::TempDir;

use crate::directory::test_receipt;
use crate::store::publish_fixture;

pub(super) fn while_folder_locked<T: Send + 'static>(
    mut store: Store,
    parallel: bool,
    operation: impl FnOnce(&mut Store, &mut dyn FnMut(Duration)) -> T + Send + 'static,
) -> T {
    let held = acquire_lock(&store.lock_path(), Duration::ZERO, &mut |_| {}).unwrap();
    let (event_tx, event_rx) = mpsc::channel();
    let (resume_tx, resume_rx) = mpsc::channel();
    let worker = thread::spawn(move || {
        let result = operation(&mut store, &mut |_| {
            event_tx.send(true).unwrap();
            resume_rx.recv().unwrap();
        });
        event_tx.send(false).unwrap();
        result
    });
    let waited = event_rx.recv().unwrap();
    drop(held);
    if waited {
        resume_tx.send(()).unwrap();
    }
    let result = worker.join().unwrap();
    assert_eq!(waited, !parallel, "folder-lock wait");
    result
}

#[test]
fn write_back_narrowed_locked_parallel_respects_folder_lock() {
    for parallel in [true, false] {
        let repo = TempDir::new().unwrap();
        let mut store = open_store(repo.path()).unwrap();
        let (plain, names) = test_receipt("unit", &current_platform(), 1, Verdict::Proven, &["t::a"]);
        let sealed = seal_receipt_built(plain.receipt, "build-one");
        let (sealed, _) =
            publish_fixture(&mut store, &sealed, &names, RunScope::Whole, b"", &json!([{"name": "t::a"}])).unwrap();
        let file = repo.path().join(format!("validation/jin/unit/{}.json", sealed.receipt.id));
        fs::remove_file(&file).unwrap();
        store.refresh().unwrap();
        let id = sealed.receipt.id.clone();
        let result = while_folder_locked(store, parallel, move |store, on_wait| {
            store.write_back_narrowed_locked_parallel(
                &id, &Narrowing::default(), parallel, Duration::ZERO, on_wait,
            ).unwrap()
        });
        assert!(result, "parallel={parallel}");
        assert_eq!(fs::read_to_string(file).unwrap(), sealed.text, "parallel={parallel}");
    }
}

#[test]
fn remove_agreeing_locked_parallel_respects_folder_lock() {
    for parallel in [true, false] {
        let repo = TempDir::new().unwrap();
        let (old, _) = test_receipt("unit", &current_platform(), 1, Verdict::Proven, &["t::a"]);
        let (plain, _) = test_receipt("unit", &current_platform(), 2, Verdict::Proven, &["t::a"]);
        let new = seal_receipt_built(plain.receipt, "build-one");
        let folder = repo.path().join("validation/jin/unit");
        fs::create_dir_all(&folder).unwrap();
        for item in [&old, &new] {
            fs::write(folder.join(format!("{}.json", item.receipt.id)), &item.text).unwrap();
        }
        let store = open_store(repo.path()).unwrap();
        let key = key_of(&new.receipt);
        let removed = while_folder_locked(store, parallel, move |store, on_wait| {
            store.remove_agreeing_locked_parallel("unit", &key, parallel, Duration::ZERO, on_wait).unwrap()
        });
        assert_eq!(removed, vec![old.receipt.id.clone()], "parallel={parallel}");
        assert!(!folder.join(format!("{}.json", old.receipt.id)).exists());
        assert!(folder.join(format!("{}.json", new.receipt.id)).is_file());
    }
}
