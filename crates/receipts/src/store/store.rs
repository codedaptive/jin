use std::path::PathBuf;

use super::StoreIndex;

/// The local store `.tensile/` of one working folder (spec s7): the index of the shared directory, the logs,
/// each run's full results, the receipts that are not shared and the start marks. Made by `open_store`.
#[derive(Debug)]
pub struct Store {
    /// The top of the working folder.
    pub(super) root: PathBuf,
    /// `<root>/.tensile`.
    pub(super) base: PathBuf,
    pub(super) index: StoreIndex,
}
