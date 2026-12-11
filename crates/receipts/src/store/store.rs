use std::path::PathBuf;

use super::{ReceiptsMode, StoreIndex};

#[derive(Debug)]
pub struct Store {
    pub(super) root: PathBuf,
    pub(super) base: PathBuf,
    pub(super) index: StoreIndex,
    pub(super) mode: ReceiptsMode,
}
