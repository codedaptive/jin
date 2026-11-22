//! A check's package cover that could not be resolved at a commit: where the check is declared, and why.

use std::fmt;
use std::ops::Deref;

/// A package cover that could not be resolved, with the place of the check that names it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PackageProblem {
    /// The repository-relative path of the `tensile.toml` that declares the check.
    pub file: String,
    /// The line, from 1, where the check's `id` value starts (as `checks::Check::line`).
    pub line: usize,
    /// The column, from 1, where the check's `id` value starts (as `checks::Check::col`).
    pub col: usize,
    /// Why the package could not be resolved: `checks::resolve_package_cover`'s error, which usually names its fix.
    pub why: String,
}

/// The why text, so `&problem` coerces to a `&str`.
impl Deref for PackageProblem {
    type Target = str;

    fn deref(&self) -> &str {
        &self.why
    }
}

/// The why text alone; the place is in the fields.
impl fmt::Display for PackageProblem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.why)
    }
}
