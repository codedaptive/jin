use std::path::PathBuf;

use super::StoreIndex;

/// The local store `.jin/` of one working folder (spec s7): the index of every receipt without its covered files,
/// the logs, each run's full results, the receipts that are not shared, the start marks and the earlier results
/// files moved out of a run's way (spec s10). Made by `open_store`.
#[derive(Debug)]
pub struct Store {
    /// The top of the working folder.
    pub(super) root: PathBuf,
    /// `<root>/.jin`.
    pub(super) base: PathBuf,
    pub(super) index: StoreIndex,
}
