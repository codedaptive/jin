//! Where each item of a check's `covers` list is written, answered from a check index.

use crate::{Check, CheckIndex, Cover};

impl CheckIndex<'_> {
    /// The positions of `check`'s `covers` items, by the rules `cover_positions` states, from the index's files.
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
