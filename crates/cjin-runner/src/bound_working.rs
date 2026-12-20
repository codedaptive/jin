use crate::{doomed_work::doomed_work, remove_unheld, working_folder_limit};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

pub fn bound_working(state: &Path, keep: &Path) {
    let slots = directories(state.join("work"))
        .flat_map(directories)
        .flat_map(directories)
        .filter(|path| path.file_name().is_some_and(|name| {
            name.as_encoded_bytes().iter().all(u8::is_ascii_digit)
        }));
    let folders: Vec<_> = directories(state.join("cargo-work")).chain(slots)
        .filter_map(|path| {
            let used = fs::metadata(path.join(".cjin-lock"))
                .or_else(|_| fs::metadata(&path)).ok()?.modified().ok()?;
            Some((path, used))
        })
        .collect();
    doomed_work(&folders, keep, SystemTime::now(), working_folder_limit(), remove_unheld);
}

fn directories(parent: PathBuf) -> impl Iterator<Item = PathBuf> {
    fs::read_dir(parent).into_iter().flatten().flatten()
        .filter(|entry| !entry.file_name().as_encoded_bytes().starts_with(b"."))
        .filter(|entry| entry.file_type().is_ok_and(|kind| kind.is_dir()))
        .map(|entry| entry.path())
}
