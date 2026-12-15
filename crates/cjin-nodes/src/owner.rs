//! The node a test belongs to.
use super::node::Node;
use super::tree::Tree;

impl Tree {
    /// The node the test in `file`, declared at `level`, belongs to. The levels face the tiers from the bottom up:
    /// the first level's tests test units, but a unit owns no test, so they belong with the second level's to the
    /// node of the tier above units that holds the file (its zone); each later level belongs to the next tier up,
    /// and every level past the top to the repository. Err when `level` is not one of the levels, or when the file
    /// is not a file of the tree, or lies in no node of the tier its level needs (a zone level's test outside
    /// every zone).
    pub fn owner(&self, file: &str, level: &str) -> Result<&Node, String> {
        let at = self.levels.iter().position(|word| word == level).ok_or_else(|| {
            format!("{file} declares level {level}, which jin.toml's levels ({}) do not list.", self.levels.join(", "))
        })?;
        let tier = at.max(1).min(self.root().tier);
        let chain = self.path_to(file);
        if chain.is_empty() {
            return Err(format!("{file} is not a file of the repository."));
        }
        chain.into_iter().find(|node| node.tier == tier).ok_or_else(|| {
            format!("{file} declares level {level}, a level inside a zone, and lies in no zone of jin.toml.")
        })
    }
}
