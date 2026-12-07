//! `HoldingReader`: a `checks::RepoReader` that holds every file it reads, so a later reader can follow the same
//! bytes.

use std::cell::RefCell;
use std::collections::BTreeMap;

use checks::{FolderEntry, RepoReader};

/// The manifests a package cover resolves from, read once and held, so a second resolution over a later read of the
/// folder follows the same manifests while listing the folder as it is then. `read_file` gives the bytes `held` has
/// for the path; a path not held is read through `inner` and, when that read succeeds, its bytes are put in `held`
/// (a failed read is not held). `list_folder` is `inner`'s, never held.
pub(crate) struct HoldingReader<'a> {
    pub(crate) inner: &'a dyn RepoReader,
    pub(crate) held: &'a RefCell<BTreeMap<String, Vec<u8>>>,
}

impl RepoReader for HoldingReader<'_> {
    fn read_file(&self, path: &str) -> Result<Vec<u8>, String> {
        if let Some(bytes) = self.held.borrow().get(path) {
            return Ok(bytes.clone());
        }
        let bytes = self.inner.read_file(path)?;
        self.held.borrow_mut().insert(path.to_owned(), bytes.clone());
        Ok(bytes)
    }

    fn list_folder(&self, folder: &str) -> Result<Vec<FolderEntry>, String> {
        self.inner.list_folder(folder)
    }
}
