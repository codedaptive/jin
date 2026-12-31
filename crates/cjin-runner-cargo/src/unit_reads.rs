use super::Cargo;
use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

impl Cargo<'_> {
    pub(super) fn unit_reads(
        &self, reads: &BTreeSet<PathBuf>, kinds: &BTreeMap<PathBuf, &'static str>, unresolved: &BTreeSet<PathBuf>,
    ) -> cjin_rows::ReadRows {
        self.ctx.evaluator.rows_from_reads(reads, kinds, unresolved, self.ctx.tracked, &BTreeSet::new())
    }
}

#[cfg(test)]
#[path = "unit_reads_tests.rs"]
mod tests;
