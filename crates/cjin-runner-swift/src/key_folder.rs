use super::{Place, TestBuilds, run_folder::RunFolder};
use crate::folder_key::folder_key;
use std::{fs, io, path::{Path, PathBuf}};

impl TestBuilds {
    pub(super) fn key_folder(&self, work: &Path, end: Option<std::time::Instant>) -> Result<PathBuf, String> {
        let mut place = self.place.lock().unwrap_or_else(|e| e.into_inner());
        if matches!(*place, Place::Undecided) {
            *place = RunFolder::open(&self.top, end).map_or(Place::State, Place::Run);
        }
        if let Place::Run(run) = &*place { return Ok(run.path.clone()); }
        let key = work.join(folder_key(&self.top));
        let error = |e: io::Error| format!("4:{}: {e}", key.display());
        fs::create_dir_all(&key).map_err(error)?;
        fs::write(key.join(".cjin-folder"), self.top.to_string_lossy().as_bytes()).map_err(error)?;
        Ok(key)
    }
}
