//! One node of the tree.

/// The id of the repository node.
pub const ROOT: &str = "repo";

/// A node: its id (`repo`, `zone:<name>` or `unit:<path>`), its tier (0 for a unit, counting up to the repository),
/// the paths it was declared with (a zone's `paths`; a unit's file; empty for the repository), the files it holds,
/// sorted, its parent and its children, sorted by id.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Node {
    pub id: String,
    pub tier: usize,
    pub paths: Vec<String>,
    pub files: Vec<String>,
    pub parent: Option<String>,
    pub children: Vec<String>,
}

impl Node {
    /// Whether `file` is one of this node's files.
    pub fn holds(&self, file: &str) -> bool {
        self.files.binary_search_by(|f| f.as_str().cmp(file)).is_ok()
    }
}
