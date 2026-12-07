use super::{RefusedCopy, Store};

impl Store {
    /// Each store copy under `.jin/receipts/` that is not a receipt, by its check's folder and id, with why. Such a
    /// copy never answers, so it never changes status's answer, and it is reported (spec s7), whether or not the
    /// directory holds the same receipt. The answer comes from the index loaded at `open_store` or the last refresh.
    pub fn refused_copies(&self) -> Vec<RefusedCopy> {
        self.index.refused_copies.clone()
    }
}
