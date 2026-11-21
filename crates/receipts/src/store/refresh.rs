use std::io;

use super::{load_index, Store};

impl Store {
    /// Reads the index from disk again, as `open_store` does: another caller may have published since, or the
    /// directory changed under the store.
    pub fn refresh(&mut self) -> io::Result<()> {
        self.index = load_index(&self.root, &self.base)?;
        Ok(())
    }
}
