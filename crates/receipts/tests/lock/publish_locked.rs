use std::{fs, path::Path, time::Duration};

use receipts::{
    current_platform, open_store, seal_receipt_built, PublishError, PublishLockedError, Published, RunScope,
    StagedRunOutput, Store, Verdict, STORE_DIR,
};
use serde_json::json;
use tempfile::TempDir;

use crate::directory::test_receipt;
use super::answer_path_locks::while_folder_locked;

/// A store in a fresh repository holding one staged log, and the output that publishes it: a receipt for `unit`
/// naming the test `t::a`, sealed with the staged log. The logs folder is returned so the source log outlives the call.
fn staged_output() -> (TempDir, TempDir, Store, StagedRunOutput) {
    let repo = TempDir::new().unwrap();
    let logs = TempDir::new().unwrap();
    let log = logs.path().join("run.log");
    fs::write(&log, b"known run log\n").unwrap();
    let store = open_store(repo.path()).unwrap();
    let staged = store.stage_log_path(&log).unwrap();
    let (plain, test_names) = test_receipt("unit", &current_platform(), 1, Verdict::Proven, &["t::a"]);
    let mut receipt = plain.receipt;
    receipt.log = staged.log.clone();
    let sealed = seal_receipt_built(receipt, "build-one");
    let output = StagedRunOutput { sealed, test_names, scope: RunScope::Whole, staged, results: json!([{"name": "t::a"}]) };
    (repo, logs, store, output)
}

#[test]
fn publish_staged_locked_respects_folder_lock() {
    for parallel in [true, false] {
        let (repo, _logs, store, output) = staged_output();
        let id = output.sealed.receipt.id.clone();
        let text = output.sealed.text.clone();
        let published = while_folder_locked(store, parallel, move |store, on_wait| {
            store.publish_staged_locked("unit", parallel, Duration::ZERO, on_wait, output).unwrap()
        });
        assert_eq!(published, Published { shared: true, removed: vec![] }, "parallel={parallel}");
        assert_eq!(fs::read_to_string(repo.path().join(format!("validation/jin/unit/{id}.json"))).unwrap(), text, "parallel={parallel}");
        assert_eq!(fs::read(repo.path().join(format!(".jin/logs/{id}.log"))).unwrap(), b"known run log\n", "parallel={parallel}");
    }
}

/// Makes one step of `publish_staged_locked` fail, with real files: the store, the repository's top and the output.
type Break = fn(&Store, &Path, &mut StagedRunOutput);
/// A row: its name, the check's `parallel` flag, the step it breaks and whether an error is the one that step gives.
type Row = (&'static str, bool, Break, fn(&PublishLockedError) -> bool);

#[test]
fn publish_staged_locked_publishes_nothing_on_each_error() {
    let rows: [Row; 3] = [
        // A folder in the lock file's place cannot be opened as the folder's lock.
        ("folder", false, |store, _, _| fs::create_dir(store.lock_path()).unwrap(), |error| {
            matches!(error, PublishLockedError::Folder(_))
        }),
        ("check", true, |store, _, _| fs::create_dir_all(store.check_lock_path("unit")).unwrap(), |error| {
            matches!(error, PublishLockedError::Check(_))
        }),
        // Names that are not the receipt's list: publish_staged refuses the receipt.
        ("publish", true, |_, _, output| output.test_names = vec!["t::b".into()], |error| {
            matches!(error, PublishLockedError::Publish(PublishError::ListMismatch { .. }))
        }),
    ];
    for (name, parallel, make_fail, is_expected) in rows {
        let (repo, _logs, mut store, mut output) = staged_output();
        let id = output.sealed.receipt.id.clone();
        make_fail(&store, repo.path(), &mut output);
        let error = store.publish_staged_locked("unit", parallel, Duration::ZERO, &mut |_| {}, output).unwrap_err();
        assert!(is_expected(&error), "{name}: {error:?}");
        assert!(!repo.path().join(format!("validation/jin/unit/{id}.json")).exists(), "{name}: receipt published");
        assert!(!repo.path().join(format!(".jin/logs/{id}.log")).exists(), "{name}: log published");
        assert!(!repo.path().join(format!(".jin/receipts/unit/{id}.json")).exists(), "{name}: store receipt kept");
        assert!(!repo.path().join(format!(".jin/results/{id}.json")).exists(), "{name}: results kept");
    }
}

#[test]
fn a_folder_in_the_index_lock_place_leaves_the_publish_as_it_would_be() {
    let (repo, _logs, mut store, output) = staged_output();
    let id = output.sealed.receipt.id.clone();
    let text = output.sealed.text.clone();
    let index = repo.path().join(STORE_DIR).join("index.json");
    let before = fs::read(&index).unwrap();
    let lock = repo.path().join(STORE_DIR).join("index.lock");
    fs::remove_file(&lock).unwrap();
    fs::create_dir(lock).unwrap();

    let published = store.publish_staged_locked("unit", true, Duration::ZERO, &mut |_| {}, output).unwrap();

    assert_eq!(published, Published { shared: true, removed: vec![] });
    assert_eq!(fs::read(repo.path().join(format!("validation/jin/unit/{id}.json"))).unwrap(), text.as_bytes());
    assert_eq!(fs::read(repo.path().join(format!(".jin/logs/{id}.log"))).unwrap(), b"known run log\n");
    assert_eq!(fs::read(index).unwrap(), before);
    assert!(store.receipt(&id).is_some_and(|stored| stored.in_directory));
}

/// Spec s7: an index that cannot be saved is left as it was, and the call's answer and receipts are the same.
#[test]
fn a_folder_in_the_index_place_leaves_the_publish_as_it_would_be() {
    let (repo, _logs, mut store, output) = staged_output();
    let id = output.sealed.receipt.id.clone();
    let text = output.sealed.text.clone();
    let index = repo.path().join(STORE_DIR).join("index.json");
    if index.exists() {
        fs::remove_file(&index).unwrap();
    }
    fs::create_dir(&index).unwrap();
    let published = store.publish_staged_locked("unit", true, Duration::ZERO, &mut |_| {}, output).unwrap();
    assert_eq!(published, Published { shared: true, removed: vec![] });
    assert_eq!(fs::read_to_string(repo.path().join(format!("validation/jin/unit/{id}.json"))).unwrap(), text);
    assert_eq!(fs::read(repo.path().join(format!(".jin/logs/{id}.log"))).unwrap(), b"known run log\n");
    assert!(index.is_dir());
}
