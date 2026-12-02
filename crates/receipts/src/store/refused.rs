use super::Store;

impl Store {
    /// One line for each file in the shared directory that is not a receipt, naming it from the top of the
    /// repository and why (item 16).
    pub fn refused(&self) -> Vec<String> {
        self.index.refused.clone()
    }
}
