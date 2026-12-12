use super::{refused_line, Store};

impl Store {
    /// One line for each file in the shared directory that is not a receipt (`refused_files`), naming it from the
    /// top of the repository and why (item 16).
    pub fn refused(&self) -> Vec<String> {
        self.refused_files().iter().map(|error| refused_line(&self.root, error)).collect()
    }
}
