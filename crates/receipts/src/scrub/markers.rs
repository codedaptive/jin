//! The one home of the markers the scrub writes in place of what it takes out.

/// Written for an absolute path, and for a value that is one.
pub(super) const PATH: &str = "[path]";
/// Written for a value that is not an absolute path.
pub(super) const ENV: &str = "[env]";
/// Written for the host name.
pub(super) const HOST: &str = "[host]";
