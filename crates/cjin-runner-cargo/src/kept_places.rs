use super::{bare_blob::bare_blob, Cargo};
use cjin_rows::{blob_id, Row, WT};
use std::collections::BTreeSet;

const KEPT: usize = 8;
const BARE: &str = "bare";
const PLACE: &str = "place";
const MODULE: &str = "module";
const KEY: &str = "key";

impl Cargo<'_> {
    fn placements_unit(root: &str) -> String {
        format!("placed:{root}")
    }

    pub(super) fn keep_places(&self, root: &str, ids: &[String], rows: &[Row]) -> Result<(), String> {
        let Some(store) = self.reads else { return Ok(()) };
        let unit = Self::placements_unit(root);
        let key = cjin_rows::registration_key(rows);
        let placed = self.placed.lock().unwrap_or_else(|e| e.into_inner());
        let mut kept: Vec<Row> = ids.iter().filter_map(|id| placed.get(id).filter(|file| !file.ends_with('/')).map(|file| Row::new(PLACE, id, file))).collect();
        drop(placed);
        let mut files: BTreeSet<_> = kept.iter().map(|r| r.hash.clone()).collect();
        for row in rows.iter().filter(|r| r.kind == WT) {
            if !files.contains(&row.name) { continue; }
            let Some(bytes) = self.bytes_of(&row.name) else { continue };
            if blob_id(&bytes) == row.hash {
                kept.push(Row::new(BARE, &row.name, bare_blob(&bytes)));
                files.remove(&row.name);
            }
        }
        let modules = self.modules.lock().unwrap_or_else(|e| e.into_inner());
        kept.extend(modules.iter().filter(|file| cjin_cases::path_within(root, file)).map(|file| Row::new(MODULE, file, "")));
        drop(modules);
        kept.extend(rows.iter().cloned());
        self.store.save_build_reads(store, &unit, &key, &kept);
        let mut index = vec![Row::new(KEY, &key, "")];
        if let Some(previous) = self.store.build_reads(store, &unit, KEY) {
            index.extend(previous.iter().filter(|r| r.kind == KEY && r.name != key).cloned());
        }
        index.truncate(KEPT);
        self.store.save_build_reads(store, &unit, KEY, &index);
        Ok(())
    }

    fn level_line_only(&self, row: &Row, current: &str, rows: &[Row]) -> bool {
        if row.kind != WT { return false; }
        let Some(bare) = rows.iter().find(|r| r.kind == BARE && r.name == row.name) else { return false };
        let Some(bytes) = self.bytes_of(&row.name) else { return false };
        blob_id(&bytes) == current && bare_blob(&bytes) == bare.hash
    }

    fn listing_current(&self, rows: &[Row]) -> Option<bool> {
        let mut unchanged = true;
        for row in rows.iter().filter(|r| !matches!(r.kind.as_str(), PLACE | MODULE | BARE)) {
            let current = self.ctx.evaluator.current(row);
            if current == row.hash { continue; }
            if !self.level_line_only(row, &current, rows) { return None; }
            unchanged = false;
        }
        Some(unchanged)
    }

    fn adopt_places(&self, rows: &[Row], current: bool) {
        let places = rows.iter().filter(|r| r.kind == PLACE && self.ctx.tracked.contains(&r.hash));
        let modules = rows.iter().filter(|r| r.kind == MODULE).map(|r| &r.name);
        if current {
            let mut placed = self.placed.lock().unwrap_or_else(|e| e.into_inner());
            for row in places {
                placed.entry(row.name.clone()).or_insert(row.hash.clone());
            }
            drop(placed);
            self.modules.lock().unwrap_or_else(|e| e.into_inner()).extend(modules.cloned());
            return;
        }
        let names: BTreeSet<_> = modules.collect();
        let mut held = self.held.lock().unwrap_or_else(|e| e.into_inner());
        let mut flags = self.held_modules.lock().unwrap_or_else(|e| e.into_inner());
        for row in places {
            held.entry(row.name.clone()).or_insert_with(|| {
                flags.entry(row.hash.clone()).or_insert_with(|| names.contains(&row.hash));
                row.hash.clone()
            });
        }
    }

    pub(super) fn kept_place(&self, root: &str, id: &str) -> Result<Option<String>, String> {
        let Some(store) = self.reads else { return Ok(None) };
        let mut loaded = self.places_loaded.lock().unwrap_or_else(|e| e.into_inner());
        if loaded.insert(root.to_string()) {
            let unit = Self::placements_unit(root);
            let index = self.store.build_reads(store, &unit, KEY);
            for key in index.iter().flat_map(|keys| keys.iter()).filter(|r| r.kind == KEY) {
                let kept = self.store.build_reads(store, &unit, &key.name);
                let rows = kept.as_ref().map(|rows| &rows[..]).unwrap_or_default();
                let Some(current) = self.listing_current(rows) else { continue };
                self.adopt_places(rows, current);
                if current { break; }
            }
        }
        drop(loaded);
        Ok(self.placed.lock().unwrap_or_else(|e| e.into_inner()).get(id).cloned())
    }
}

#[cfg(test)]
#[path = "kept_places_tests.rs"]
mod tests;
