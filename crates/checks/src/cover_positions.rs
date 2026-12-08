//! Where each item of a check's `covers` list is written, for a check `read_checks` returned.

use crate::{Check, CheckFile, CheckIndex};

/// The 1-based line and column (the column in characters) of each item of `check`'s `covers` list, at the item's
/// opening quote: the same convention as `read_checks`' problems. The i-th position is that of the i-th
/// `Cover::Paths` entry. Empty for `Cover::Repository` and `Cover::Package`, when no check table in the file of
/// `files` at `check.file` has an `id` value starting at the check's line and column, or when the list written there
/// has a different length from the check's paths (a cover the caller replaced). `Check` carries no positions; this is how a caller gets them,
/// from the same files it gave `read_checks`. The one-shot form of `CheckIndex::cover_positions`: it
/// builds an index per call, so it parses `check.file` again each time; ask a `CheckIndex` for many checks.
pub fn cover_positions(files: &[CheckFile], check: &Check) -> Vec<(usize, usize)> {
    CheckIndex::new(files).cover_positions(check)
}

#[cfg(test)]
#[path = "cover_positions_tests.rs"]
mod cover_positions_tests;
