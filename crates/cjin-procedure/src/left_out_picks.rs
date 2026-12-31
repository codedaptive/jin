use crate::scope::Scope;
use crate::selection::Selection;
use crate::World;
use std::collections::BTreeMap;

pub(crate) fn left_out_picks(
    world: &World,
    scope: &Scope,
    id: &str,
    level: &str,
    picked: &mut Selection,
) -> Result<Vec<(String, String)>, cjin_runner::RunFault> {
    if scope.left_out.is_empty() {
        return Ok(Vec::new());
    }
    let mut omitted = BTreeMap::new();
    for test in picked.ids.keys().filter(|test| picked.failure_holds.get(*test) != Some(&true)) {
        if let Some(file) = crate::write::file_of(world, test)?.filter(|f| scope.left_out.contains(f)) {
            omitted.insert(test.clone(), file);
        }
    }
    picked.ids.retain(|test, _| !omitted.contains_key(test));
    for picks in [&mut picked.files, &mut picked.uncertain] {
        picks.retain(|file, _| {
            if scope.left_out.contains(file) {
                omitted.insert(file.clone(), file.clone());
                return false;
            }
            true
        });
    }
    if picked.all.is_some() {
        for (file, declared) in &scope.declared {
            if declared == level && scope.left_out.contains(file) && scope.owns(id, level, file) {
                omitted.insert(file.clone(), file.clone());
            }
        }
    }
    Ok(omitted.into_iter().collect())
}
