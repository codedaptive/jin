use super::linked::linked;
use crate::{built_for::built_for, module_cache::module_cache};
use std::{fs, io, path::{Path, PathBuf}};

pub(super) fn remove(
    dir: &Path,
    stale: &[(String, String)],
    names: &[String],
    top: bool,
    failed: &mut Option<(PathBuf, io::Error)>,
) -> Result<(), (PathBuf, io::Error)> {
    let read_error = |error| (dir.to_path_buf(), error);
    for entry in fs::read_dir(dir).map_err(read_error)? {
        let entry = entry.map_err(read_error)?;
        let name = entry.file_name();
        let name = name.to_string_lossy();
        if top && matches!(name.as_ref(), "checkouts" | "repositories") { continue; }
        let folder = entry.file_type().map_err(|error| (entry.path(), error))?.is_dir();
        if stale.iter().any(|(target, module)| built_for(&name, target, module))
            || (!stale.is_empty() && linked(&name, folder, names))
            || module_cache(&name, folder)
        {
            let path = entry.path();
            if let Err(error) = procio::remove_entry_result(&path, folder) {
                failed.get_or_insert((path, error));
            }
        } else if folder {
            remove(&entry.path(), stale, names, false, failed)?;
        }
    }
    Ok(())
}

#[cfg(test)]
#[path = "remove_tests.rs"]
mod tests;
