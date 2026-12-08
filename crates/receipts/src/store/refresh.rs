use std::io;

use super::{load_index, Store};

impl Store {
    /// Reads the index from disk again, as `open_store` does, reading again only the directory files whose stamps
    /// changed or are racy against its `built_at_ns`, the file system's clock taken before the stamps and reads it
    /// holds: another caller may have published since, or the directory changed under the store.
    pub fn refresh(&mut self) -> io::Result<()> {
        self.index = load_index(&self.root, &self.base)?;
        Ok(())
    }
}
