use super::Evaluator;
use cjin_rows::{Row, DIRECTORY, LIST, STAT, WT};
use std::collections::BTreeSet;

impl Evaluator {
    pub(super) fn hashed_now(&self, row: &Row) -> String {
        if row.kind == LIST {
            if let Some((_, excluded)) = row.hash.split_once('/') {
                return self.filtered_listing(&row.name, excluded);
            }
        }
        match (row.kind.as_str(), &self.commit) {
            (WT, Some(tree)) => tree.state(&row.name),
            (STAT, Some(tree)) => match tree.state(&row.name).as_str() {
                "-" => "-".into(),
                DIRECTORY => DIRECTORY.into(),
                _ => "f".into(),
            },
            (LIST, Some(tree)) => tree.list(&row.name, |rel, folder| self.passes_over(rel, folder)),
            (LIST, None) if self.visible.is_some() => self.listing_digest(&row.name, &BTreeSet::new()),
            _ => self.machine(row),
        }
    }
}

#[cfg(test)]
#[path = "hashed_now_tests.rs"]
mod hashed_now_tests;
