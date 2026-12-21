use super::{TestBuilds, linked::linked};
use crate::{Record, built_for::built_for, stale_targets::stale_targets};
use std::{fs, io, path::Path};

impl TestBuilds {
    pub fn prune(&self, root: &str, now: &Record) -> io::Result<Vec<String>> {
        let mut slots = self.slots.lock().unwrap_or_else(|e| e.into_inner());
        let Some(slot) = slots.get_mut(root) else { return Ok(Vec::new()) };
        let Some(old) = slot.origin.as_ref() else { return Ok(Vec::new()) };
        let stale = stale_targets(old, now);
        if !stale.is_empty() { remove(&slot.path, &stale)?; }
        slot.origin = None;
        Ok(stale.into_iter().map(|(target, _)| target).collect())
    }
}

fn remove(dir: &Path, stale: &[(String, String)]) -> io::Result<()> {
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let name = entry.file_name();
        if name == ".cjin-lock" { continue; }
        let folder = entry.file_type()?.is_dir();
        let name = name.to_string_lossy();
        if stale.iter().any(|(target, module)| built_for(&name, target, module) || linked(&name, folder, target, module)) {
            if folder { fs::remove_dir_all(entry.path())?; } else { fs::remove_file(entry.path())?; }
        } else if folder {
            remove(&entry.path(), stale)?;
        }
    }
    Ok(())
}
