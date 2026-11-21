use super::EntryContent;

/// One entry of the folder a check may cover.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CoverEntry {
    /// Repo-relative, `/`-separated.
    pub path: String,
    pub content: EntryContent,
}
