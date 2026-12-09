//! `EntriesReader::of`: a reader over a folder read, with the read's own left-out paths.
//!
//! Its sibling unit test proves the reader takes the read's entries; reading a file that holds only its id (from
//! disk, or from git's object store for a left-out path) is proved by tests/run_check/pattern_left_out_key.rs and
//! tests/run_check/package_cover.rs.

use std::borrow::Cow;
use std::sync::OnceLock;

use super::entries_reader::EntriesReader;
use super::folder_read::FolderRead;

impl<'a> EntriesReader<'a> {
    /// A reader over `folder`'s entries under its `root`, with the left-out paths the read recorded, so it asks
    /// nothing more of the folder to tell which they are.
    pub fn of(folder: &'a FolderRead) -> Self {
        Self {
            entries: &folder.entries,
            root: Some(&folder.root),
            by_path: OnceLock::new(),
            left_out: OnceLock::from(Ok(Cow::Borrowed(&folder.left_out))),
        }
    }
}
