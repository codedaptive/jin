use super::BeforeRun;
use crate::{Row, UNCHECKED, WT};
use std::collections::BTreeMap;
use std::time::SystemTime;

impl BeforeRun {
    pub fn new<'a>(rows: impl IntoIterator<Item = &'a Row>, taken: SystemTime) -> BeforeRun {
        let mut hashes: BTreeMap<String, String> = BTreeMap::new();
        for row in rows.into_iter().filter(|row| row.kind == WT) {
            hashes
                .entry(row.name.clone())
                .and_modify(|hash| {
                    if *hash != row.hash {
                        *hash = UNCHECKED.to_string();
                    }
                })
                .or_insert_with(|| row.hash.clone());
        }
        BeforeRun { taken, hashes }
    }
}
