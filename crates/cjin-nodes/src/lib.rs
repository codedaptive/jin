//! The tree of nodes Jin works over: the repository, its zones and their units, and the level each test belongs to.
//! Pure logic: built from `jin.toml`'s levels and zones and the repository's file list.
mod build;
mod node;
mod owner;
mod tree;
pub use node::{Node, ROOT};
pub use tree::Tree;
