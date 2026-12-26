use crate::SiblingLock;
use std::path::Path;

impl SiblingLock {
    pub fn path(&self) -> &Path {
        &self.path
    }
}
