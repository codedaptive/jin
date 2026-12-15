//! The node a test belongs to.
use super::node::Node;
use super::tree::Tree;

impl Tree {
    /// The node the test in `file`, declared at `level`, belongs to: the node holding the file at the tier its level
    /// faces (`tier_of`). Err when `level` is not one of the levels, when the file is not a file of the tree, or when
    /// it lies in no node of that tier (a zone level's test outside every zone).
    pub fn owner(&self, file: &str, level: &str) -> Result<&Node, String> {
        let tier = self.tier_of(level).ok_or_else(|| {
            format!("{file} declares level {level}, which jin.toml's levels ({}) do not list.", self.levels.join(", "))
        })?;
        let chain = self.path_to(file);
        if chain.is_empty() {
            return Err(format!("{file} is not a file of the repository."));
        }
        chain.into_iter().find(|node| node.tier == tier).ok_or_else(|| {
            format!("{file} declares level {level}, a level inside a zone, and lies in no zone of jin.toml.")
        })
    }
}
