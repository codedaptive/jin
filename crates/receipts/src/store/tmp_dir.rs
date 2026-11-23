use std::path::PathBuf;

use super::layout::TMP;
use super::Store;

impl Store {
    /// The store's scratch folder for `write_atomic`: `<root>/.tensile/tmp`. Made by `open_store`, which empties
    /// dead writers' leftovers from it.
    pub(crate) fn tmp_dir(&self) -> PathBuf {
        self.base.join(TMP)
    }
}
