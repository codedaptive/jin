//! What `propose_check_file_with_also` proposes for a repository's top.

use crate::Shape;

/// A proposed check file, or why none could be proposed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Proposal {
    /// A `jin.toml` for the repository's top: its whole text, and each shape found, in order.
    File { shapes: Vec<Shape>, text: String },
    /// No shape this build knows; `why` says in one line what was looked for and not found.
    NoShape { why: String },
}
