use super::{folder_state::folder_state, out_state::out_state, rows_from_reads::canonical, Evaluator};
use cjin_rows::{Row, OUT};
use std::collections::{BTreeMap, BTreeSet};

impl Evaluator {
    pub(super) fn snapshot(&self) -> Vec<Row> {
        let entries: BTreeSet<_> = self.outside.iter()
            .map(|entry| (self.real.resolve)(entry).unwrap_or_else(|| canonical(entry)))
            .collect();
        let mut paths = BTreeMap::new();
        for entry in entries {
            if entry.is_dir() {
                let (hash, leaves) = folder_state(&entry);
                for leaf in leaves {
                    paths.entry(leaf).or_insert(None);
                }
                paths.insert(entry, Some(hash));
            } else {
                paths.entry(entry).or_insert(None);
            }
        }
        paths.into_iter().map(|(path, hash)| {
            Row::new(OUT, path.to_string_lossy(), hash.unwrap_or_else(|| out_state(&path)))
        }).collect()
    }
}
