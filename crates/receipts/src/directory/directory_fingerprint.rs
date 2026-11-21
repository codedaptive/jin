use std::fs;
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

use crate::digest::sha256_hex;

use super::{directory_root, sorted_entries};

/// A hash of what the shared directory holds: SHA-256 over one line `<path>\0<length>\0<mtime nanos>\n` per file
/// under `validation/tensile/` (path relative to it, `/`-separated), lines sorted. A pull, merge or checkout that
/// adds, removes or rewrites a file there changes it, so the store knows to read the directory again. No
/// directory gives the hash of empty input.
pub fn directory_fingerprint(repo_root: &Path) -> String {
    let root = directory_root(repo_root);
    let mut files = Vec::new();
    collect_files(&root, &mut files);
    let mut lines: Vec<String> = files.iter().filter_map(|path| file_line(&root, path)).collect();
    lines.sort();
    sha256_hex(lines.concat().as_bytes())
}

/// Every file below `dir`; links are listed as files and never followed.
fn collect_files(dir: &Path, files: &mut Vec<PathBuf>) {
    for path in sorted_entries(dir) {
        if path.symlink_metadata().is_ok_and(|meta| meta.is_dir()) {
            collect_files(&path, files);
        } else {
            files.push(path);
        }
    }
}

fn file_line(root: &Path, path: &Path) -> Option<String> {
    let meta = fs::symlink_metadata(path).ok()?;
    let relative: Vec<String> = path
        .strip_prefix(root)
        .ok()?
        .components()
        .map(|part| part.as_os_str().to_string_lossy().into_owned())
        .collect();
    let mtime = meta.modified().ok().and_then(|time| time.duration_since(UNIX_EPOCH).ok()).map_or(0, |d| d.as_nanos());
    Some(format!("{}\0{}\0{mtime}\n", relative.join("/"), meta.len()))
}
