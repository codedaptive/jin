use crate::receipt::ReceiptFileError;

use super::Store;

impl Store {
    /// Each file in the shared directory that is not a receipt, with why, from the index without reading it: a file
    /// stays here until its stamp changes and it is read again. In path order.
    pub fn refused_files(&self) -> Vec<ReceiptFileError> {
        self.index.files.iter().filter_map(|file| file.outcome.as_ref().err().cloned()).collect()
    }
}
