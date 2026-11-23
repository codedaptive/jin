//! One Cargo package of a repository, as far as proposing its checks needs.

/// A Cargo package and the kinds of test target it has.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct CargoPackage {
    /// Its `[package]` name.
    pub(crate) name: String,
    /// Its folder, repository-relative; `.` is the top.
    pub(crate) folder: String,
    /// It has a library target.
    pub(crate) lib: bool,
    /// It has at least one binary target.
    pub(crate) bins: bool,
    /// It has at least one `tests/` target.
    pub(crate) integration: bool,
}
