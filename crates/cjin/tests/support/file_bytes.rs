use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

pub(super) fn file_bytes(root: &Path, skip: &[&str]) -> BTreeMap<PathBuf, Vec<u8>> {
    fn add(root: &Path, dir: &Path, skip: &[&str], found: &mut BTreeMap<PathBuf, Vec<u8>>) {
        for entry in std::fs::read_dir(dir).unwrap() {
            let entry = entry.unwrap();
            if skip.iter().any(|name| entry.file_name() == *name) {
                continue;
            }
            let path = entry.path();
            if entry.file_type().unwrap().is_dir() {
                add(root, &path, skip, found);
            } else {
                found.insert(path.strip_prefix(root).unwrap().to_path_buf(), std::fs::read(&path).unwrap());
            }
        }
    }
    let mut found = BTreeMap::new();
    add(root, root, skip, &mut found);
    found
}
