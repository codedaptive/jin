use std::collections::BTreeMap;
use std::fs::{self, OpenOptions};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use receipts::{check_dir, open_store, RunScope, Verdict};
use tempfile::TempDir;

use crate::support::receipt;

#[derive(Debug, PartialEq, Eq)]
enum Entry {
    Directory(SystemTime),
    File(Vec<u8>, SystemTime),
}

fn snapshot(root: &Path) -> BTreeMap<PathBuf, Entry> {
    fn visit(root: &Path, path: &Path, entries: &mut BTreeMap<PathBuf, Entry>) {
        let metadata = fs::metadata(path).unwrap();
        let relative = path.strip_prefix(root).unwrap().to_path_buf();
        if metadata.is_dir() {
            entries.insert(relative, Entry::Directory(metadata.modified().unwrap()));
            for entry in fs::read_dir(path).unwrap() {
                visit(root, &entry.unwrap().path(), entries);
            }
        } else {
            entries.insert(relative, Entry::File(fs::read(path).unwrap(), metadata.modified().unwrap()));
        }
    }
    let mut entries = BTreeMap::new();
    visit(root, root, &mut entries);
    entries
}

const IDS: [&str; 3] = ["3c9cf8c8b0c4cde4", "d147ab921d5fc9b3", "f5c79d842912ed5c"];

#[test]
fn an_answered_open_leaves_the_store_byte_for_byte() {
    let repo = TempDir::new().unwrap();
    let shared = check_dir(repo.path(), "unit");
    let local = repo.path().join(".jin/receipts/unit");
    fs::create_dir_all(&shared).unwrap();
    fs::create_dir_all(&local).unwrap();

    let mut ids = Vec::new();
    for (started, folder) in [(100, &shared), (200, &shared), (300, &local)] {
        let (sealed, _, _) = receipt(RunScope::Whole, "linux-x86_64", started, Verdict::Proven);
        fs::write(folder.join(format!("{}.json", sealed.receipt.id)), sealed.text).unwrap();
        ids.push(sealed.receipt.id);
    }
    assert_eq!(ids, IDS);
    let [first, second, local_id] = IDS;
    fs::write(local.join(format!("{local_id}.scope")), "\"failed\"").unwrap();

    let racy = shared.join(format!("{first}.json"));
    let file = OpenOptions::new().write(true).open(&racy).unwrap();
    file.set_modified(file.metadata().unwrap().modified().unwrap() + Duration::from_secs(86400)).unwrap();
    drop(file);

    let store = open_store(repo.path()).unwrap();
    drop(store);
    let base = repo.path().join(".jin");
    assert!(base.join("index.json").is_file());
    fs::remove_file(base.join("index.lock")).unwrap();
    let before = snapshot(&base);

    let store = open_store(repo.path()).unwrap();
    let mut found: Vec<_> = store.receipts("unit").into_iter()
        .map(|stored| (stored.receipt.id, stored.in_directory)).collect();
    found.sort();
    let mut expected = vec![(local_id.to_owned(), false), (second.to_owned(), true), (first.to_owned(), true)];
    expected.sort();
    assert_eq!(found, expected);
    assert_eq!(snapshot(&base), before);
}
