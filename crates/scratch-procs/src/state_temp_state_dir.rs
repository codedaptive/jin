use std::path::PathBuf;

use crate::state_temp::StateTemp;

impl StateTemp {
    pub fn state_dir(&self) -> PathBuf {
        self.path.join("ting")
    }
}
