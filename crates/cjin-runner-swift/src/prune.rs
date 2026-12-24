use super::{TestBuilds, linked::linked};
use crate::{Record, built_for::built_for, stale_targets::stale_targets};
use std::{fs, io, path::Path};

impl TestBuilds {
    pub fn prune(&self, root: &str, now: &Record) -> io::Result<Vec<String>> {
        let mut slots = self.slots.lock().unwrap_or_else(|e| e.into_inner());
        let Some(slot) = slots.get_mut(root) else { return Ok(Vec::new()) };
        let Some(old) = slot.origin.as_ref() else { return Ok(Vec::new()) };
        let stale = stale_targets(old, now);
        if !stale.is_empty() {
            let mut names: Vec<_> = stale.iter().flat_map(|(t, m)| [t.clone(), m.clone()]).collect();
            for (product, targets) in &old.products {
                if stale.iter().any(|(target, _)| targets.contains(target)) {
                    names.push(product.clone());
                }
            }
            remove(&slot.path, &stale, &names, true)?;
        }
        slot.origin = None;
        Ok(stale.into_iter().map(|(target, _)| target).collect())
    }
}

fn remove(dir: &Path, stale: &[(String, String)], names: &[String], top: bool) -> io::Result<()> {
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let name = entry.file_name();
        let name = name.to_string_lossy();
        if name == ".cjin-lock" || (top && matches!(name.as_ref(), "checkouts" | "repositories")) { continue; }
        let folder = entry.file_type()?.is_dir();
        if stale.iter().any(|(target, module)| built_for(&name, target, module)) || linked(&name, folder, names) {
            if folder { procio::remove_scratch_home(&entry.path())?; } else { fs::remove_file(entry.path())?; }
        } else if folder {
            remove(&entry.path(), stale, names, false)?;
        }
    }
    Ok(())
}
