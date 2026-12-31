use std::path::Path;

use crate::state_temp::StateTemp;

impl StateTemp {
    pub fn path(&self) -> &Path {
        &self.path
    }
}
