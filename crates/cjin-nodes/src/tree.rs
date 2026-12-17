//! The tree and its lookups.
use super::node::{Node, ROOT};
use std::collections::BTreeMap;

/// The nodes by id and the level words, lowest first. The repository is the one node with no parent.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tree {
    pub(super) nodes: BTreeMap<String, Node>,
    pub(super) levels: Vec<String>,
}

impl Tree {
    /// The repository node.
    pub fn root(&self) -> &Node {
        &self.nodes[ROOT]
    }

    /// The node with `id`.
    pub fn node(&self, id: &str) -> Option<&Node> {
        self.nodes.get(id)
    }

    /// The children of the node with `id`, by id; none for an unknown id.
    pub fn children(&self, id: &str) -> Vec<&Node> {
        self.node(id).map_or_else(Vec::new, |node| node.children.iter().filter_map(|c| self.node(c)).collect())
    }

    /// The nodes holding `file`, from the deepest up to the repository; empty for a file the tree does not hold.
    pub fn path_to(&self, file: &str) -> Vec<&Node> {
        if let Some(unit) = self.nodes.get(&format!("unit:{file}")).filter(|n| n.holds(file)) {
            let mut chain = vec![unit];
            let mut parent = unit.parent.as_deref();
            while let Some(id) = parent {
                let Some(node) = self.nodes.get(id) else { break };
                chain.push(node);
                parent = node.parent.as_deref();
            }
            return chain;
        }
        let mut chain = Vec::new();
        let mut next = Some(self.root()).filter(|root| root.holds(file));
        while let Some(node) = next {
            chain.push(node);
            next = node.children.iter().filter_map(|c| self.node(c)).find(|child| child.holds(file));
        }
        chain.reverse();
        chain
    }

    /// The files of the repository that no zone holds: they belong to the repository node only.
    pub fn unzoned(&self) -> Vec<&str> {
        let root = self.root();
        let zoned: std::collections::HashSet<&str> = root.children.iter()
            .filter_map(|c| self.node(c))
            .flat_map(|child| child.files.iter().map(String::as_str))
            .collect();
        root.files.iter().map(String::as_str).filter(|file| !zoned.contains(file)).collect()
    }

    /// The nodes of `tier`, by id.
    pub fn at_tier(&self, tier: usize) -> Vec<&Node> {
        self.nodes.values().filter(|node| node.tier == tier).collect()
    }

    /// The tier the tests of `level` belong to: the levels face the tiers from the bottom up, the first two both
    /// facing the tier above the units (a unit owns no test), each later level the next tier up, and every level
    /// past the top the repository's. None for a word not listed.
    pub fn tier_of(&self, level: &str) -> Option<usize> {
        let at = self.levels.iter().position(|word| word == level)?;
        Some(at.max(1).min(self.root().tier))
    }

    /// The level words, lowest first.
    pub fn levels(&self) -> &[String] {
        &self.levels
    }

    /// The level words `level` covers: itself and every level listed before it. None for a word not listed.
    pub fn covered(&self, level: &str) -> Option<&[String]> {
        let at = self.levels.iter().position(|word| word == level)?;
        Some(&self.levels[..=at])
    }
}
