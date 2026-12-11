use std::fs;
use std::path::Path;

use tempfile::TempDir;

use crate::directory::test_receipt;
use crate::receipt::Verdict;

use super::{load_index, open_store, StoreIndex};

/// Puts receipt `n` of check `unit` in the directory and returns its id.
fn share(repo: &Path, n: u64) -> String {
    let (sealed, _) = test_receipt("unit", "linux-x86_64", n, Verdict::Proven, &["a"]);
    let folder = repo.join("validation/jin/unit");
    fs::create_dir_all(&folder).unwrap();
    fs::write(folder.join(format!("{}.json", sealed.receipt.id)), &sealed.text).unwrap();
    sealed.receipt.id
}

/// `index` without its build time, which each rebuild takes afresh.
fn without_build_time(index: &StoreIndex) -> StoreIndex {
    StoreIndex { built_at_ns: None, ..index.clone() }
}

fn on_disk(base: &Path) -> StoreIndex {
    serde_json::from_slice(&fs::read(base.join("index.json")).unwrap()).unwrap()
}

#[cfg(unix)]
#[test]
fn a_saved_index_for_the_directory_as_it_stands_is_used_as_it_is() {
    use std::path::PathBuf;

    use crate::receipt::ReceiptFileError;

    use super::{save_index, update_index, RefusedCopy};

    let repo = TempDir::new().unwrap();
    let base = repo.path().join(".jin");
    share(repo.path(), 1);
    let (mut saved, _) = update_index(repo.path(), &base, None, false);
    // Built after every stamp it holds, so no file is racy whatever the clock's tick.
    let latest = saved.files.iter().filter_map(|file| file.stamp).map(|stamp| stamp.mtime_ns.max(stamp.ctime_ns)).max();
    saved.built_at_ns = latest.map(|latest| latest + 1);
    // A store copy that is not on disk: only an index used as it is holds it.
    saved.refused_copies.push(RefusedCopy {
        check_folder: "kept".into(),
        id: "0000000000000000".into(),
        error: ReceiptFileError::NotJson { path: PathBuf::from("kept") },
    });
    save_index(&base, &saved).unwrap();
    let bytes = fs::read(base.join("index.json")).unwrap();
    let written = fs::metadata(base.join("index.json")).unwrap().modified().unwrap();

    assert_eq!(load_index(repo.path(), &base).unwrap(), saved);
    assert_eq!(fs::read(base.join("index.json")).unwrap(), bytes, "nothing saved");
    assert_eq!(fs::metadata(base.join("index.json")).unwrap().modified().unwrap(), written, "nothing saved");
}

/// With no stamp (`stamp_of` gives none off unix), a saved index is never used as it is while the directory holds a
/// receipt file, so each load reads every directory file again.
#[cfg(not(unix))]
#[test]
fn without_a_stamp_each_load_reads_every_directory_file_again() {
    use crate::receipt::RECEIPT_TEXT_PARSES;

    let repo = TempDir::new().unwrap();
    let base = repo.path().join(".jin");
    share(repo.path(), 1);
    share(repo.path(), 2);
    for load in 1..=3 {
        let before = RECEIPT_TEXT_PARSES.with(|c| c.get());
        let index = load_index(repo.path(), &base).unwrap();
        assert_eq!(RECEIPT_TEXT_PARSES.with(|c| c.get()) - before, 2, "load {load}");
        assert!(index.files.iter().all(|file| file.stamp.is_none()), "load {load}");
        if load == 1 {
            assert!(base.join("index.json").exists(), "the first load saved the index");
        }
    }
}

#[test]
fn an_index_of_another_version_or_none_is_rebuilt_and_saved_as_version_3() {
    let repo = TempDir::new().unwrap();
    let base = repo.path().join(".jin");
    let id = share(repo.path(), 1);
    let rows = [
        ("another version", r#"{"version":4,"files":[],"receipts":[],"refused_copies":[],"replaces":{}}"#),
        ("version 2", r#"{"version":2,"fingerprint":"x","receipts":[],"refused":[],"refused_copies":[],"replaces":{}}"#),
        ("no version", r#"{"fingerprint":"x","receipts":[],"refused":["old"]}"#),
    ];
    for (case, text) in rows {
        fs::create_dir_all(&base).unwrap();
        fs::write(base.join("index.json"), text).unwrap();
        let index = load_index(repo.path(), &base).unwrap();
        let ids: Vec<_> = index.receipts.iter().map(|stored| stored.receipt.id.clone()).collect();
        assert_eq!(ids, vec![id.clone()], "{case}");
        assert_eq!(index.version, 3, "{case}");
        assert_eq!(index.files.len(), 1, "{case}");
        assert_eq!(on_disk(&base), index, "{case}");
    }
}

#[test]
fn a_directory_change_is_read_and_saved() {
    let repo = TempDir::new().unwrap();
    let base = repo.path().join(".jin");
    assert!(load_index(repo.path(), &base).unwrap().receipts.is_empty());
    let id = share(repo.path(), 1);

    let index = load_index(repo.path(), &base).unwrap();
    let ids: Vec<_> = index.receipts.iter().map(|stored| stored.receipt.id.clone()).collect();
    assert_eq!(ids, vec![id]);
    assert_eq!(on_disk(&base), index);
}

#[test]
fn an_unreadable_index_is_rebuilt() {
    let repo = TempDir::new().unwrap();
    let base = repo.path().join(".jin");
    open_store(repo.path()).unwrap();
    share(repo.path(), 1);
    let expected = load_index(repo.path(), &base).unwrap();
    assert_eq!(expected.receipts.len(), 1);
    let mut malformed = serde_json::to_value(&expected).unwrap();
    malformed["receipts"][0]["receipt"]["durations"] = serde_json::json!({"wall":"measured","cpu":"measured","build":"not_observed"});
    malformed["receipts"][0]["receipt"]["time"].as_object_mut().unwrap().remove("wall_seconds");
    for (case, text) in [("torn", "{ torn".to_owned()), ("measured without number", malformed.to_string())] {
        fs::write(base.join("index.json"), text).unwrap();
        let index = load_index(repo.path(), &base).unwrap();
        assert_eq!(without_build_time(&index), without_build_time(&expected), "{case}");
        assert_eq!(on_disk(&base), index, "{case}");
    }
}
