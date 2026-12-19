//! Ting's placements kept with the listing they were made for, so a later invocation answered by that stored listing
//! places its tests the same way, never by a guess and never by another listing's placements.
use super::Cargo;
use cjin_rows::Row;

/// How many listings of one package keep their placements.
const KEPT: usize = 8;
const PLACE: &str = "place";
/// A row naming a file that holds a test module alone, known by what compiled it.
const MODULE: &str = "module";
/// A row of the index of a package's kept listings: the key of a listing's placements.
const KEY: &str = "key";

impl Cargo<'_> {
    /// The store's unit under which the placements of the tests of package `root` are kept.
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
        let modules = self.modules.lock().unwrap_or_else(|e| e.into_inner());
        kept.extend(modules.iter().filter(|file| cjin_cases::path_within(root, file)).map(|file| Row::new(MODULE, file, "")));
        drop(modules);
        kept.extend(rows.iter().cloned());
        self.store.save_build_reads(store, &unit, &key, &kept);
        let mut index = vec![Row::new(KEY, &key, "")];
        index.extend(self.store.build_reads(store, &unit, KEY).unwrap_or_default().into_iter().filter(|r| r.kind == KEY && r.name != key));
        index.truncate(KEPT);
        self.store.save_build_reads(store, &unit, KEY, &index);
        Ok(())
    }

    pub(super) fn rows_current<'r>(&self, rows: impl IntoIterator<Item = &'r Row>) -> bool {
        rows.into_iter().all(|r| self.ctx.evaluator.current(r) == r.hash)
    }

    pub(super) fn kept_place(&self, root: &str, id: &str) -> Result<Option<String>, String> {
        let Some(store) = self.reads else { return Ok(None) };
        let mut loaded = self.places_loaded.lock().unwrap_or_else(|e| e.into_inner());
        if loaded.insert(root.to_string()) {
            let unit = Self::placements_unit(root);
            for key in self.store.build_reads(store, &unit, KEY).unwrap_or_default().into_iter().filter(|r| r.kind == KEY) {
                let rows = self.store.build_reads(store, &unit, &key.name).unwrap_or_default();
                if !self.rows_current(rows.iter().filter(|r| r.kind != PLACE && r.kind != MODULE)) {
                    continue;
                }
                let visible = |file: &str| self.visible.contains(file);
                let mut placed = self.placed.lock().unwrap_or_else(|e| e.into_inner());
                for row in rows.iter().filter(|r| r.kind == PLACE && visible(&r.hash)) {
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
