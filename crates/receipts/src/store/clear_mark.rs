use std::io;
use std::path::Path;

use super::{remove_if_present, Store};

impl Store {
    /// Removes the mark `mark_start` returned, once its run has finished; a mark already gone is not an error.
    pub fn clear_mark(&self, mark: &Path) -> io::Result<()> {
        remove_if_present(mark)
    }
}
