//! `Unseen`: a program of the run the tracer could not watch.

use std::path::PathBuf;

use crate::unseen_why::UnseenWhy;

/// A program whose reads the traced run did not see, and why (spec s8): what it read is missing from `read`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Unseen {
    /// The program, as the run started it, made absolute where it could be.
    pub program: PathBuf,
    pub why: UnseenWhy,
}
