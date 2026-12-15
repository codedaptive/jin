//! Which tests of a node at a level the change needs (rulings 18 to 21).
use crate::scope::{Changed, Scope};
use crate::World;
use cjin_rows::{LIST, OUT, STAT, WT};
use std::collections::BTreeMap;

/// The tests picked for one node at one level: test files with why each was picked, and test ids an earlier run saw
/// read a changed file, with the file.
#[derive(Debug, Default)]
pub(crate) struct Selection {
    pub files: BTreeMap<String, Vec<String>>,
    pub ids: BTreeMap<String, Vec<String>>,
}

/// The tests of node `id` at `level` the change needs: those Ting reaches from the changed files, those whose earlier
/// recorded reads include a changed file, and test files that are themselves new or changed. With `full`, every test
/// file of the node at that level. Nothing else.
pub(crate) fn select(world: &World, scope: &Scope, id: &str, level: &str, changed: &Changed, full: Option<&str>)
    -> Result<Selection, String> {
    let mut picked = Selection::default();
    let ours = |file: &str| scope.owns(id, level, file);
    if let Some(because) = full {
        for file in scope.listing.keys().filter(|f| ours(f)) {
            picked.files.entry(file.clone()).or_default().push(format!("full run: {because}"));
        }
    }
    if let Some(reach) = scope.reach.get(&changed.files) {
        for test in reach.tests.keys().filter(|f| ours(f)) {
            let why = if reach.uncertain.contains(test) { "reached through uncertain edges" } else { "reached from the change" };
            picked.files.entry(test.clone()).or_default().push(why.to_string());
        }
    }
    for file in changed.files.iter().filter(|f| ours(f)) {
        picked.files.entry(file.clone()).or_default().push("new or changed test file".to_string());
    }
    let mut reads = Vec::new();
    for file in &changed.files {
        let folder = file.rsplit_once('/').map_or(".", |(folder, _)| folder);
        reads.extend([(WT, file.as_str(), file), (STAT, file.as_str(), file), (LIST, folder, file)]);
    }
    reads.extend(changed.outside.iter().map(|file| (OUT, file.as_str(), file)));
    for (kind, name, file) in reads {
        for (test, _) in world.store.readers(kind, name).map_err(|e| format!("4:{e}"))? {
            let why = format!("an earlier run read {file}");
            let reasons = picked.ids.entry(test).or_default();
            if !reasons.contains(&why) {
                reasons.push(why);
            }
        }
    }
    for reasons in picked.files.values_mut() {
        reasons.dedup();
    }
    Ok(picked)
}
