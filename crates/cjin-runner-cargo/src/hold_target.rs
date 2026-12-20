use super::{reserved_names::RESERVED_NAMES, target_lock::BUSY, Cargo};
use std::io::Write;
use std::path::Path;

fn mark_folder(dir: &Path, top: &Path) -> Result<(), String> {
    let error = |e: std::io::Error| format!("4:{}: {e}", dir.display());
    if dir.join(cjin_runner::FILLING).try_exists().map_err(error)? {
        cjin_runner::clear_except(dir, RESERVED_NAMES).map_err(error)?;
    }
    let mut marker = tempfile::NamedTempFile::new_in(dir).map_err(|e| e.to_string())?;
    writeln!(marker, "{}", top.display()).map_err(|e| e.to_string())?;
    marker.persist(dir.join(".cjin-folder")).map_err(|e| e.to_string())?;
    Ok(())
}

impl Cargo<'_> {
    pub(super) fn hold_target(&self, root: &str, meta: std::sync::Arc<serde_json::Value>) -> Result<std::sync::Arc<serde_json::Value>, String> {
        let workspace = super::workspace_meta::workspace_of(self, root);
        let mut outputs = self.outputs.lock().unwrap_or_else(|e| e.into_inner());
        let mut slots = self.slot.lock().unwrap_or_else(|e| e.into_inner());
        let top = self.ctx.evaluator.top();
        super::sweep_work::sweep_work(self.ctx.state);
        super::sweep_bin::sweep_bin(&self.ctx.state.join("bin"));
        let base = super::work_folder::work_folder(self.ctx.state, top, &workspace);
        let mut dir = slots.get(&workspace).unwrap_or(&base).clone();
        for n in 1.. {
            match outputs.reserve(&dir, top) {
                Ok(()) => break,
                Err(busy) if busy.starts_with(BUSY) => {
                    dir = base.clone();
                    dir.as_mut_os_string().push(format!("-{n}"));
                }
                Err(error) => return Err(error),
            }
        }
        if let Err(error) = mark_folder(&dir, top) {
            if !slots.contains_key(&workspace) {
                let key = dir.canonicalize().ok();
                super::discard::discard(&dir, &self.ctx.state.join("cargo-work"), &dir.file_name().unwrap_or_default().to_string_lossy());
                if let Some(key) = key {
                    outputs.locks.remove(&key);
                }
            }
            return Err(error);
        }
        if let Some(own) = meta["target_directory"].as_str() {
            outputs.own_targets.entry(workspace.clone()).or_insert_with(|| own.into());
        }
        let mut held = (*meta).clone();
        held["target_directory"] = serde_json::Value::from(dir.to_string_lossy().as_ref());
        let held = std::sync::Arc::new(held);
        self.metadata.lock().unwrap_or_else(|e| e.into_inner()).insert(workspace.clone(), held.clone());
        slots.insert(workspace, dir);
        Ok(held)
    }
}
