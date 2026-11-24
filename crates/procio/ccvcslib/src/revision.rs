//! `Revision`: one revision of a working copy's history.

/// An opaque revision id, as the version-control system prints it.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Revision(pub String);
