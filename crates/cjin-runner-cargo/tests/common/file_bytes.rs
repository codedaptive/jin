use std::{collections::BTreeMap, fs, path::{Path, PathBuf}};

pub fn file_bytes(root: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
    fn visit(root: &Path, dir: &Path, files: &mut BTreeMap<PathBuf, Vec<u8>>) {
        for entry in fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            let name = path.file_name().unwrap().to_string_lossy();
            if [".cjin-lock", ".cjin-origin"].contains(&name.as_ref()) { continue; }
            if path.is_dir() { visit(root, &path, files); }
            else { files.insert(path.strip_prefix(root).unwrap().to_path_buf(), fs::read(&path).unwrap()); }
        }
    }
    let mut files = BTreeMap::new();
    visit(root, root, &mut files);
    files
}
