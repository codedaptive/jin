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

    /// The nodes holding `file`, from its unit up to the repository; empty for a file the tree does not hold.
    pub fn path_to(&self, file: &str) -> Vec<&Node> {
        let mut chain = Vec::new();
        let mut next = self.node(&format!("unit:{file}"));
        while let Some(node) = next {
            chain.push(node);
            next = node.parent.as_deref().and_then(|p| self.node(p));
        }
        chain
    }

    /// The level words `level` covers: itself and every level listed before it. None for a word not listed.
    pub fn covered(&self, level: &str) -> Option<&[String]> {
        let at = self.levels.iter().position(|word| word == level)?;
        Some(&self.levels[..=at])
    }
}
