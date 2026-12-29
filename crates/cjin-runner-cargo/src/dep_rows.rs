#[path = "rows_from_dep_info.rs"]
mod rows_from_dep_info;

use super::dep_gap::DepGap;
use cjin_rows::{Row, RowSource};
use rows_from_dep_info::rows_from_dep_info;
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum DepRows {
    Read(Vec<Row>),
    Unknown(DepGap),
}

pub(super) fn dep_rows(candidates: &[PathBuf], base: &Path, target_dir: &Path, evaluator: &dyn RowSource, tracked: &BTreeSet<String>) -> DepRows {
    for path in candidates {
        match rows_from_dep_info(path, base, target_dir, evaluator, tracked) {
            Ok(Some(rows)) => return DepRows::Read(rows),
            Err(reason) => return DepRows::Unknown(DepGap::Unreadable(reason)),
            Ok(None) => continue,
        }
    }
    DepRows::Unknown(DepGap::Absent(format!(
        "{}: the dep-info Cargo wrote for it is gone, so what it was built from is unknown",
        candidates.first().map_or(base, PathBuf::as_path).display()
    )))
}

#[cfg(test)]
#[path = "dep_rows_tests.rs"]
mod tests;
