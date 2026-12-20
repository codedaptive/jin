use crate::{doomed_work::doomed_work, remove_unheld, working_folder_limit};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

pub fn bound_working(state: &Path, keep: &Path) {
    let now = SystemTime::now();
    let _ = fs::File::options().write(true).open(keep.join(".cjin-lock"))
        .and_then(|file| file.set_modified(now));
    let marked = |path: &PathBuf| path.join(".cjin-folder").is_file();
    let cargo = directories(state.join("cargo-work")).filter(marked);
    let slots = directories(state.join("swift/work"))
        .filter(marked)
        .flat_map(directories)
        .flat_map(directories)
        .filter(|path| path.file_name().is_some_and(|name| {
            name.as_encoded_bytes().iter().all(u8::is_ascii_digit)
        }));
    let folders: Vec<_> = cargo.chain(slots)
        .filter_map(|path| {
            let lock = fs::metadata(path.join(".cjin-lock")).ok()?;
            if !lock.is_file() { return None; }
            Some((path, lock.modified().ok()?))
        })
        .collect();
    doomed_work(&folders, keep, now, working_folder_limit(), remove_unheld);
}

fn directories(parent: PathBuf) -> impl Iterator<Item = PathBuf> {
    fs::read_dir(parent).into_iter().flatten().flatten()
        .filter(|entry| !entry.file_name().as_encoded_bytes().starts_with(b"."))
        .filter(|entry| entry.file_type().is_ok_and(|kind| kind.is_dir()))
        .map(|entry| entry.path())
}
