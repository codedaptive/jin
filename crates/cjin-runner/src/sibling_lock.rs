use crate::HeldLock;
use std::path::PathBuf;

pub struct SiblingLock {
    pub(super) folder: PathBuf,
    pub(super) path: PathBuf,
    pub(super) held: Option<HeldLock>,
}
