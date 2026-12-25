//! Ting's placements kept with the listing they were made for, so a later invocation answered by that stored listing
//! places its tests the same way, never by a guess and never by another listing's placements.
use super::Cargo;
use cjin_rows::{Row, WT};
use std::collections::BTreeSet;

const KEPT: usize = 8;
pub(super) const PLACE: &str = "place";
pub(super) const MODULE: &str = "module";
pub(super) const BODY: &str = "body";
pub(super) const KEY: &str = "key";

impl Cargo<'_> {
    /// The store's unit under which the placements of the tests of package `root` are kept.
    pub(super) fn placements_unit(root: &str) -> String {
        format!("placed:{root}")
    }

    pub(super) fn keep_places(&self, root: &str, ids: &[String], rows: &[Row]) -> Result<(), String> {
        let Some(store) = self.reads else { return Ok(()) };
        let unit = Self::placements_unit(root);
        let key = cjin_rows::registration_key(rows);
        let placed = self.placed.lock().unwrap_or_else(|e| e.into_inner());
        let mut kept: Vec<Row> = ids.iter().filter_map(|id| placed.get(id).filter(|file| !file.ends_with('/')).map(|file| Row::new(PLACE, id, file))).collect();
        drop(placed);
        let modules = self.modules.lock().unwrap_or_else(|e| e.into_inner());
        kept.extend(modules.iter().filter(|file| cjin_cases::path_within(root, file)).map(|file| Row::new(MODULE, file, "")));
        drop(modules);
        let files: BTreeSet<&str> = kept.iter().map(|r| if r.kind == PLACE { r.hash.as_str() } else { r.name.as_str() }).collect();
        let bodies: BTreeSet<Row> = rows.iter().filter(|r| r.kind == WT && files.contains(r.name.as_str()) && cjin_runner::rows_current(self.ctx.evaluator, [*r])).filter_map(|r| self.body_row(&r.name)).collect();
        kept.extend(bodies);
        kept.extend(rows.iter().cloned());
        self.store.save_build_reads(store, &unit, &key, &kept);
        let mut index = vec![Row::new(KEY, &key, "")];
        index.extend(self.store.build_reads(store, &unit, KEY).unwrap_or_default().into_iter().filter(|r| r.kind == KEY && r.name != key));
        index.truncate(KEPT);
        self.store.save_build_reads(store, &unit, KEY, &index);
        Ok(())
    }

    pub(super) fn kept_place(&self, root: &str, id: &str) -> Result<Option<String>, String> {
        let Some(store) = self.reads else { return Ok(None) };
        let mut loaded = self.places_loaded.lock().unwrap_or_else(|e| e.into_inner());
        if loaded.insert(root.to_string()) {
            let unit = Self::placements_unit(root);
            for key in self.store.build_reads(store, &unit, KEY).unwrap_or_default().into_iter().filter(|r| r.kind == KEY) {
                let rows = self.store.build_reads(store, &unit, &key.name).unwrap_or_default();
                if !self.listing_holds(&rows) {
                    continue;
                }
                let mut placed = self.placed.lock().unwrap_or_else(|e| e.into_inner());
                for row in rows.iter().filter(|r| r.kind == PLACE && self.ctx.tracked.contains(&r.hash)) {
                    placed.entry(row.name.clone()).or_insert(row.hash.clone());
                }
                drop(placed);
                let mut modules = self.modules.lock().unwrap_or_else(|e| e.into_inner());
                modules.extend(rows.into_iter().filter(|r| r.kind == MODULE).map(|r| r.name));
                break;
            }
        }
        drop(loaded);
        Ok(self.placed.lock().unwrap_or_else(|e| e.into_inner()).get(id).cloned())
    }
}

#[cfg(test)]
#[path = "kept_places_tests.rs"]
mod tests;
