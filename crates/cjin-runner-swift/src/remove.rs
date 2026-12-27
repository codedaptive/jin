use super::linked::linked;
use crate::{built_for::built_for, module_cache::module_cache};
use std::{fs, io, path::Path};

pub(super) fn remove(dir: &Path, stale: &[(String, String)], names: &[String], top: bool, failed: &mut Option<io::Error>) -> io::Result<()> {
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let name = entry.file_name();
        let name = name.to_string_lossy();
        if top && matches!(name.as_ref(), "checkouts" | "repositories") { continue; }
        let folder = entry.file_type()?.is_dir();
        if stale.iter().any(|(target, module)| built_for(&name, target, module))
            || (!stale.is_empty() && linked(&name, folder, names))
            || module_cache(&name, folder)
        {
            let path = entry.path();
            if let Err(error) = procio::remove_entry_result(&path, folder) {
                failed.get_or_insert_with(|| io::Error::new(error.kind(), format!("could not remove {}: {error}", path.display())));
            }
        } else if folder {
            remove(&entry.path(), stale, names, false, failed)?;
        }
    }
    Ok(())
}
