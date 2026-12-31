#![cfg(unix)]
use std::{fs, io, path::{Path, PathBuf}};
use tempfile::TempDir;

pub fn outside_any_index() -> (TempDir, PathBuf) {
    let mut failures = Vec::new();
    for root in [std::env::temp_dir(), env!("CARGO_TARGET_TMPDIR").into(), "/tmp".into(), "/var/tmp".into()] {
        match scratch_in(&root) {
            Ok(scratch) => return scratch,
            Err(error) => failures.push(format!("{}: {error}", root.display())),
        }
    }
    panic!("setup fault: no scratch folder outside a .ccting index:\n{}", failures.join("\n"));
}

fn scratch_in(root: &Path) -> io::Result<(TempDir, PathBuf)> {
    for folder in root.canonicalize()?.ancestors() {
        let index = folder.join(".ccting");
        match fs::symlink_metadata(&index) {
            Ok(_) => return Err(io::Error::other(format!("found {}", index.display()))),
            Err(error) if error.kind() == io::ErrorKind::NotFound => continue,
            Err(error) => return Err(io::Error::other(format!("{}: {error}", index.display()))),
        }
    }
    let temp = tempfile::tempdir_in(root)?;
    let canonical = temp.path().canonicalize()?;
    Ok((temp, canonical))
}
