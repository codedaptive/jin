use super::EntryContent;

/// One entry of the code a check may cover: a file, link or submodule, by its repo-relative path.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CoverEntry {
    /// Repo-relative, `/`-separated.
    pub path: String,
    pub content: EntryContent,
}
