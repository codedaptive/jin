use std::collections::BTreeMap;
use std::fs;

use tempfile::TempDir;

use crate::directory::{directory_fingerprint, test_receipt};
use crate::receipt::Verdict;

use super::{load_index, open_store, save_index, StoreIndex};

#[test]
fn a_saved_index_for_the_directory_as_it_stands_is_used_as_it_is() {
    let repo = TempDir::new().unwrap();
    let base = repo.path().join(".jin");
    let saved = StoreIndex {
        version: StoreIndex::VERSION,
        fingerprint: directory_fingerprint(repo.path()),
        receipts: Vec::new(),
        refused: vec!["kept".into()],
        refused_copies: Vec::new(),
        replaces: BTreeMap::new(),
    };
    save_index(&base, &saved).unwrap();
    assert_eq!(load_index(repo.path(), &base).unwrap(), saved);
}

#[test]
fn an_index_of_another_version_or_none_is_rebuilt_whatever_its_fingerprint() {
    let repo = TempDir::new().unwrap();
    let base = repo.path().join(".jin");
    let (sealed, _) = test_receipt("unit", "linux-x86_64", 1, Verdict::Proven, &["a"]);
    let folder = repo.path().join("validation/jin/unit");
    fs::create_dir_all(&folder).unwrap();
    fs::write(folder.join(format!("{}.json", sealed.receipt.id)), &sealed.text).unwrap();
    let fingerprint = directory_fingerprint(repo.path());
    let other = StoreIndex { version: 3, fingerprint: fingerprint.clone(), ..StoreIndex::default() };
    let before_replaces = StoreIndex { version: 1, fingerprint: fingerprint.clone(), ..StoreIndex::default() };
    let rows = [
        ("another version", serde_json::to_string(&other).unwrap()),
        ("version 1, without replaces", serde_json::to_string(&before_replaces).unwrap()),
        ("no version", format!(r#"{{"fingerprint":"{fingerprint}","receipts":[],"refused":["old"]}}"#)),
    ];
    for (case, text) in rows {
        fs::create_dir_all(&base).unwrap();
        fs::write(base.join("index.json"), text).unwrap();
        let index = load_index(repo.path(), &base).unwrap();
        let ids: Vec<_> = index.receipts.iter().map(|stored| stored.receipt.id.clone()).collect();
        assert_eq!(ids, vec![sealed.receipt.id.clone()], "{case}");
        assert_eq!(index.version, 2, "{case}");
        assert!(index.refused.is_empty(), "{case}");
        let on_disk: StoreIndex = serde_json::from_slice(&fs::read(base.join("index.json")).unwrap()).unwrap();
        assert_eq!(on_disk, index, "{case}");
    }
}

#[test]
fn a_stale_fingerprint_rebuilds_from_the_directory_and_saves() {
    let repo = TempDir::new().unwrap();
    let base = repo.path().join(".jin");
    save_index(&base, &StoreIndex { fingerprint: "old".into(), ..StoreIndex::default() }).unwrap();
    let (sealed, _) = test_receipt("unit", "linux-x86_64", 1, Verdict::Proven, &["a"]);
    let folder = repo.path().join("validation/jin/unit");
    fs::create_dir_all(&folder).unwrap();
    fs::write(folder.join(format!("{}.json", sealed.receipt.id)), &sealed.text).unwrap();

    let index = load_index(repo.path(), &base).unwrap();
    assert_eq!(index.receipts.len(), 1);
    assert_eq!(index.receipts[0].receipt.id, sealed.receipt.id);
    assert_eq!(index.fingerprint, directory_fingerprint(repo.path()));
    let on_disk: StoreIndex = serde_json::from_slice(&fs::read(base.join("index.json")).unwrap()).unwrap();
    assert_eq!(on_disk, index);
}

#[test]
fn an_unreadable_index_is_rebuilt() {
    let repo = TempDir::new().unwrap();
    let base = repo.path().join(".jin");
    open_store(repo.path()).unwrap();
    let (sealed, _) = test_receipt("unit", "linux-x86_64", 1, Verdict::Proven, &["a"]);
    let folder = repo.path().join("validation/jin/unit");
    fs::create_dir_all(&folder).unwrap();
    fs::write(folder.join(format!("{}.json", sealed.receipt.id)), &sealed.text).unwrap();
    let expected = load_index(repo.path(), &base).unwrap();
    assert_eq!(expected.receipts.len(), 1);
    let mut malformed = serde_json::to_value(&expected).unwrap();
    malformed["receipts"][0]["receipt"]["durations"] = serde_json::json!({"wall":"measured","cpu":"measured","build":"not_observed"});
    malformed["receipts"][0]["receipt"]["time"].as_object_mut().unwrap().remove("wall_seconds");
    for (case, text) in [("torn", "{ torn".to_owned()), ("measured without number", malformed.to_string())] {
        fs::write(base.join("index.json"), text).unwrap();
        let index = load_index(repo.path(), &base).unwrap();
        assert_eq!(index, expected, "{case}");
        let saved: StoreIndex = serde_json::from_slice(&fs::read(base.join("index.json")).unwrap()).unwrap();
        assert_eq!(saved, expected, "{case}");
    }
}
