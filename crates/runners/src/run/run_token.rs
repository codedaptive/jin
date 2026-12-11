use std::fs;
use std::path::{Path, PathBuf};

pub(crate) const RUN_TOKEN_VAR: &str = "CCJIN_RUN_TOKEN";
pub(crate) const RUN_TOKEN_LINE: &str = "ccjin run token 1\n";

#[derive(Debug)]
pub struct RunToken {
    pub(super) path: PathBuf,
    pub(super) made: Vec<PathBuf>,
}

impl RunToken {
    pub fn path(&self) -> &Path {
        &self.path
    }
}

impl Drop for RunToken {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.path);
        for folder in &self.made {
            let _ = fs::remove_dir(folder);
        }
    }
}
