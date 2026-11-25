use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

/// Every file under `dir`, by its path from `dir` ('/'-separated) to its bytes; a link maps to its target's path.
/// The top-level `.git/` and `target/` are skipped: git's own records and the build move on every call, and neither
/// is what ccjin writes. A missing `dir` gives an empty map.
pub fn snapshot(dir: &Path) -> BTreeMap<String, Vec<u8>> {
    let mut files = BTreeMap::new();
    walk(dir, "", &mut files);
    files
}

fn walk(dir: &Path, prefix: &str, files: &mut BTreeMap<String, Vec<u8>>) {
    let Ok(entries) = fs::read_dir(dir) else { return };
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        if prefix.is_empty() && (name == ".git" || name == "target") {
            continue;
        }
        let rel = format!("{prefix}{name}");
        let Ok(kind) = entry.file_type() else { continue };
        if kind.is_dir() {
            walk(&entry.path(), &format!("{rel}/"), files);
        } else if kind.is_symlink() {
            let target = fs::read_link(entry.path()).unwrap_or_default();
            files.insert(rel, target.to_string_lossy().into_owned().into_bytes());
        } else {
            files.insert(rel, fs::read(entry.path()).unwrap_or_default());
        }
    }
}
