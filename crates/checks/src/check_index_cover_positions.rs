//! Where each item of a check's `covers` list is written, answered from a check index.

use crate::{Check, CheckIndex, Cover};

impl CheckIndex<'_> {
    /// The 1-based line and column (the column in characters) of each item of `check`'s `covers` list, at the item's
    /// opening quote: the same convention as `read_checks`' problems. The i-th position is that of the i-th
    /// `Cover::Paths` entry. Empty for `Cover::Repository` and `Cover::Package`, when no check table in the index's
    /// file at `check.file` has an `id` value starting at the check's line and column, or when the list written there
    /// has a different length from the check's paths (a cover the caller replaced). `Check` carries no positions; this
    /// is how a caller gets them.
    pub fn cover_positions(&self, check: &Check) -> Vec<(usize, usize)> {
        let Cover::Paths(paths) = &check.cover else {
            return Vec::new();
        };
        let positions = self
            .with_check_table(check, |table, lines| {
                let items = table.get("covers").and_then(|covers| covers.get_ref().as_array()).into_iter().flatten();
                items.map(|item| lines.line_col(item.span().start)).collect::<Vec<_>>()
            })
            .unwrap_or_default();
        if positions.len() == paths.len() {
            positions
        } else {
            Vec::new()
        }
    }
}

#[cfg(test)]
#[path = "check_index_cover_positions_tests.rs"]
mod check_index_cover_positions_tests;
