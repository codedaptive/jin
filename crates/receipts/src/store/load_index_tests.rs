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

    assert_eq!(load_index(repo.path(), &base), saved);
    assert_eq!(fs::read(base.join("index.json")).unwrap(), bytes, "nothing saved");
    assert_eq!(fs::metadata(base.join("index.json")).unwrap().modified().unwrap(), written, "nothing saved");
}

/// With no stamp (`stamp_of` gives none off unix), a saved index is never used as it is while the directory holds a
/// receipt file, so each load reads every directory file again; a load whose entries are unchanged saves nothing.
#[cfg(not(unix))]
#[test]
fn without_a_stamp_each_load_reads_every_directory_file_again() {
    use crate::receipt::RECEIPT_TEXT_PARSES;

    let repo = TempDir::new().unwrap();
    let base = repo.path().join(".jin");
    share(repo.path(), 1);
    share(repo.path(), 2);
    let mut saved = None;
    for load in 1..=3 {
        let before = RECEIPT_TEXT_PARSES.with(|c| c.get());
        let index = load_index(repo.path(), &base);
        assert_eq!(RECEIPT_TEXT_PARSES.with(|c| c.get()) - before, 2, "load {load}");
        assert!(index.files.iter().all(|file| file.stamp.is_none()), "load {load}");
        let bytes = fs::read(base.join("index.json")).unwrap();
        assert_eq!(*saved.get_or_insert_with(|| bytes.clone()), bytes, "load {load}: index.json as load 1 saved it");
        assert_eq!(on_disk(&base), index, "load {load}");
    }
}

/// A row's setup of a save that fails, given the repository and `.jin/`.
type Setup = fn(&Path, &Path) -> Option<Vec<String>>;

/// Gives `<base>/tmp/` back its usual mode, so a row that made it read-only leaves a folder TempDir can remove.
#[cfg(unix)]
fn writable_tmp(base: &Path) {
    use std::os::unix::fs::PermissionsExt;

    fs::set_permissions(base.join("tmp"), fs::Permissions::from_mode(0o755)).unwrap();
}

/// A folder in `index.json`'s place, which the save cannot rename the new index onto. The ids the load must answer
/// with.
fn folder_in_place(repo: &Path, base: &Path) -> Option<Vec<String>> {
    let id = share(repo, 1);
    fs::create_dir_all(base.join("index.json")).unwrap();
    Some(vec![id])
}

/// A saved index, then a second directory receipt with `.jin/tmp/` read-only, where the save writes the new index
/// before renaming it into place. The ids the load must answer with, in path order; `None` when a write into a
/// read-only folder succeeds here (a root user), so the row cannot be made.
#[cfg(unix)]
fn read_only_tmp(repo: &Path, base: &Path) -> Option<Vec<String>> {
    use std::os::unix::fs::PermissionsExt;

    let mut ids = vec![share(repo, 1)];
    load_index(repo, base);
    ids.push(share(repo, 2));
    ids.sort();
    let tmp = base.join("tmp");
    fs::set_permissions(&tmp, fs::Permissions::from_mode(0o555)).unwrap();
    if fs::write(tmp.join("probe"), b"").is_ok() {
        fs::remove_file(tmp.join("probe")).unwrap();
        writable_tmp(base);
        println!("tmp read-only: skipped, a write into a 0555 folder succeeds here (a root user)");
        return None;
    }
    Some(ids)
}

#[test]
fn a_failed_save_leaves_the_answer_and_the_index_as_they_were() {
    // Each row: case, the setup giving the ids the load must answer with.
    #[cfg_attr(not(unix), allow(unused_mut))]
    let mut rows: Vec<(&str, Setup)> = vec![("a folder in index.json's place", folder_in_place)];
    #[cfg(unix)]
    rows.push(("tmp read-only", read_only_tmp));
    for (case, setup) in rows {
        let repo = TempDir::new().unwrap();
        let base = repo.path().join(".jin");
        let Some(expected) = setup(repo.path(), &base) else {
            continue;
        };
        let path = base.join("index.json");
        let before = (path.is_dir(), fs::read(&path).ok());
        let index = load_index(repo.path(), &base);
        #[cfg(unix)]
        writable_tmp(&base);
        let ids: Vec<_> = index.receipts.iter().map(|stored| stored.receipt.id.clone()).collect();
        assert_eq!(ids, expected, "{case}");
        assert_eq!((path.is_dir(), fs::read(&path).ok()), before, "{case}: index.json as it was");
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
        let index = load_index(repo.path(), &base);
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
    assert!(load_index(repo.path(), &base).receipts.is_empty());
    let id = share(repo.path(), 1);

    let index = load_index(repo.path(), &base);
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
    let expected = load_index(repo.path(), &base);
    assert_eq!(expected.receipts.len(), 1);
    let mut malformed = serde_json::to_value(&expected).unwrap();
    malformed["receipts"][0]["receipt"]["durations"] = serde_json::json!({"wall":"measured","cpu":"measured","build":"not_observed"});
    malformed["receipts"][0]["receipt"]["time"].as_object_mut().unwrap().remove("wall_seconds");
    for (case, text) in [("torn", "{ torn".to_owned()), ("measured without number", malformed.to_string())] {
        fs::write(base.join("index.json"), text).unwrap();
        let index = load_index(repo.path(), &base);
        assert_eq!(without_build_time(&index), without_build_time(&expected), "{case}");
        assert_eq!(on_disk(&base), index, "{case}");
    }
}
