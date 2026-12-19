//! The tree of nodes Jin works over: the repository, its zones and their units, and the level each test belongs to.
//! Pure logic: built from `jin.toml`'s levels and zones and the repository's file list.
mod build;
mod effective_levels;
#[cfg(test)]
mod effective_levels_tests;
mod node;
mod owner;
mod tree;
mod undeclared_levels;
#[cfg(test)]
mod undeclared_levels_tests;
mod zone_of;
#[cfg(test)]
mod zone_of_tests;
pub use effective_levels::effective_levels;
pub use node::{Node, ROOT};
pub use tree::Tree;
pub use undeclared_levels::undeclared_levels;
pub use zone_of::zone_of;
