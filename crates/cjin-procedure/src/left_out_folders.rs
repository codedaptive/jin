use cjin_rows::{Row, LIST};
use std::collections::BTreeSet;

pub(crate) fn left_out_folders(left_out: &BTreeSet<String>, tracked: &BTreeSet<String>) -> BTreeSet<String> {
    let mut candidates = BTreeSet::new();
    for path in left_out {
        for (end, _) in path.match_indices('/') {
            let folder = &path[..end];
            if !matches!(folder, "" | ".") {
                candidates.insert(folder);
            }
        }
    }
    candidates.into_iter()
        .map(|folder| Row::new(LIST, folder, "-"))
        .filter(|row| cjin_rows::left_out_read(row, left_out, tracked))
        .map(|row| row.name)
        .collect()
}
