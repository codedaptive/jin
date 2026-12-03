use ccvcslib::RevisionEntry;
use checks::CheckFile;

/// A commit's check files and the tree they were chosen from, as `commit_check_files` reads them from git.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CommitFiles {
    /// The commit's full id, in lowercase hex.
    pub commit: String,
    /// The commit's whole tree as `files_at_revision` gives it, gitlinks included.
    pub listed: Vec<RevisionEntry>,
    /// Every `jin.toml` (the path's last segment exactly that) at any depth among the entries that are not gitlinks,
    /// sorted by path, its text read lossily as UTF-8.
    pub check_files: Vec<CheckFile>,
}
