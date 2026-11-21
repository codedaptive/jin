//! The caller's view of a repository: a folder on disk, or a commit tree.

use crate::FolderEntry;

/// Reads files and lists folders of one repository. Paths are repository-relative with `/`; the top is `.`.
pub trait RepoReader {
    /// The bytes of the file at `path`; `Err(why)` when it cannot be read.
    fn read_file(&self, path: &str) -> Result<Vec<u8>, String>;

    /// The entries git sees directly in `folder`, in any order; an empty list for a folder with nothing in it or
    /// none there. A submodule or nested repository is one `Folder` entry and lists as empty: only what git sees, so
    /// a reader over a folder on disk and one over a commit tree agree.
    fn list_folder(&self, folder: &str) -> Result<Vec<FolderEntry>, String>;
}
