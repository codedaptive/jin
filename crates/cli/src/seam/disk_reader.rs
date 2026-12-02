//! DiskReader: the checks crate's view of a repository's working folder, limited to the paths git sees.
//! No sibling unit test: it reads the disk. The ZIT integration::init_verb_tests covers it;
//! integration::select_by_cover_verb_tests builds it through run and status, with no package cover to read through it.
use checks::{EntryKind, FolderEntry, RepoReader};
use runners::folder_listing;
use std::path::{Path, PathBuf};

/// The working folder at `top`, seen through `paths`: the repository-relative paths git sees there (tracked, and
/// untracked but not ignored), as the caller gives them. A file outside `paths` is not read and not listed.
pub(crate) struct DiskReader {
    /// The repository's top folder.
    pub(super) top: PathBuf,
    /// The repository-relative paths, with `/`, that git sees under `top`.
    pub(super) paths: Vec<String>,
}

impl RepoReader for DiskReader {
    /// The bytes on disk of `path` when it is one of the paths git sees; else an error naming it.
    fn read_file(&self, path: &str) -> Result<Vec<u8>, String> {
        if !self.paths.iter().any(|seen| seen == path) {
            return Err(format!("{path} is not a file git sees in the repository"));
        }
        std::fs::read(self.top.join(path)).map_err(|e| format!("{path} cannot be read: {e}"))
    }

    /// The direct entries of `folder`, `runners::folder_listing` over the paths: a deeper path makes its first segment
    /// a `Folder`, and a direct path takes its kind from the disk, links not followed. A submodule is a folder git
    /// lists as one path with nothing under it, so it lists as empty.
    fn list_folder(&self, folder: &str) -> Result<Vec<FolderEntry>, String> {
        let items = self.paths.iter().map(|path| (path.as_str(), path.as_str()));
        folder_listing(items, folder, &|path| kind_on_disk(&self.top, path))
    }
}

/// What `path` under `top` is on disk, links not followed: a folder (a submodule among them), a link, or else a file.
fn kind_on_disk(top: &Path, path: &str) -> Result<EntryKind, String> {
    let file_type =
        std::fs::symlink_metadata(top.join(path)).map_err(|e| format!("{path} cannot be read: {e}"))?.file_type();
    Ok(if file_type.is_dir() {
        EntryKind::Folder
    } else if file_type.is_symlink() {
        EntryKind::Link
    } else {
        EntryKind::File
    })
}
