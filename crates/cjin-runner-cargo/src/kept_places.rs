//! Ting's placements kept with the listing they were made for, so a later invocation answered by that stored listing
//! places its tests the same way, never by a guess and never by another listing's placements.
use super::Cargo;
use cjin_rows::Row;

/// How many listings of one package keep their placements.
const KEPT: usize = 8;
/// A row naming where a test was placed: the test's id, the file (or a target's folder, ending in `/`).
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

    /// Keeps where each listed test of package `root` (`ids`) was placed and the files holding a test module alone,
    /// with `rows`, what the listing was made from (its registration): under the listing's own key, newest first in
    /// the package's index of the last few listings.
    pub(super) fn keep_places(&self, root: &str, ids: &[String], rows: &[Row]) -> Result<(), String> {
        let Some(store) = self.reads else { return Ok(()) };
        let unit = Self::placements_unit(root);
        let key = cjin_rows::registration_key(rows);
        let placed = self.placed.lock().unwrap_or_else(|e| e.into_inner());
        let mut kept: Vec<Row> = ids.iter().filter_map(|id| placed.get(id).map(|file| Row::new(PLACE, id, file))).collect();
        drop(placed);
        let modules = self.modules.lock().unwrap_or_else(|e| e.into_inner());
        kept.extend(modules.iter().filter(|file| cjin_cases::path_within(root, file)).map(|file| Row::new(MODULE, file, "")));
        drop(modules);
        kept.extend(rows.iter().cloned());
        store.save_build_reads(&unit, &key, &kept)?;
        let mut index = vec![Row::new(KEY, &key, "")];
        index.extend(store.build_reads(&unit, KEY)?.unwrap_or_default().into_iter().filter(|r| r.kind == KEY && r.name != key));
        index.truncate(KEPT);
        store.save_build_reads(&unit, KEY, &index)
    }

    /// Where Ting placed test `id` of package `root` for the newest kept listing of the package whose registration
    /// still holds (every row of what it was made from is as it was), when the file is still visible; the package's
    /// placements and test modules are loaded at once, from that one listing.
    pub(super) fn kept_place(&self, root: &str, id: &str) -> Result<Option<String>, String> {
        let Some(store) = self.reads else { return Ok(None) };
        let mut loaded = self.places_loaded.lock().unwrap_or_else(|e| e.into_inner());
        if loaded.insert(root.to_string()) {
            let unit = Self::placements_unit(root);
            for key in store.build_reads(&unit, KEY)?.unwrap_or_default().into_iter().filter(|r| r.kind == KEY) {
                let rows = store.build_reads(&unit, &key.name)?.unwrap_or_default();
                let made_from = rows.iter().filter(|r| r.kind != PLACE && r.kind != MODULE);
                if !made_from.into_iter().all(|r| self.ctx.evaluator.current(r) == r.hash) {
                    continue;
                }
                let visible = |file: &str| file.ends_with('/') || self.visible.contains(file);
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
