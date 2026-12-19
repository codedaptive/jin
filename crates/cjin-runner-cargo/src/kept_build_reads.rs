use super::build_files::combined;
use cjin_rows::{Row, WT};
use std::collections::BTreeSet;

pub(super) fn kept_build_reads(
    index: usize, edges: &[BTreeSet<usize>], rows: &[Vec<Row>], untracked: &BTreeSet<String>,
) -> Option<Vec<Row>> {
    let reads = combined(index, edges, rows);
    reads.iter().all(|row| row.kind != WT || !untracked.contains(&row.name)).then_some(reads)
}

#[cfg(test)]
#[path = "kept_build_reads_tests.rs"]
mod tests;
