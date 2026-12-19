use crate::{owner_and_name, place_among, Target};
use cjin_cases::path_within;
use cjin_ting::{Declaration, Ting, TingError};
use std::collections::{BTreeMap, BTreeSet};

pub(crate) fn place_listed(
    ting: &dyn Ting, runner_name: &str, root: &str, targets: &[Target], ours: &[(&str, &Target)],
) -> (Vec<String>, BTreeMap<String, Vec<String>>, Option<TingError>) {
    let mut found = BTreeMap::new();
    let mut failed = None;
    for target in targets {
        let names: BTreeSet<String> = ours.iter().filter(|(_, t)| t.name == target.name)
            .filter_map(|(id, t)| owner_and_name(&t.module, id).map(|(_, name)| name)).collect();
        if names.is_empty() {
            continue;
        }
        match ting.declared_all(&names.into_iter().collect::<Vec<_>>(), &target.folder) {
            Ok(answer) => { found.insert(target.name.as_str(), answer); }
            Err(e) => {
                failed = Some(e);
                break;
            }
        }
    }
    let mut tests = Vec::new();
    let mut new_holders = BTreeMap::new();
    let in_scope = |path: &str| path_within(root, path) || path_within(path, root);
    for &(id, target) in ours {
        let name = owner_and_name(&target.module, id).map(|(_, name)| name).unwrap_or_default();
        let declared: Vec<Declaration> = found.get(target.name.as_str()).and_then(|f| f.get(&name)).into_iter().flatten()
            .filter(|d| target.declares(&d.path)).cloned().collect();
        match place_among(&declared, &target.module, id, &target.folder) {
            Ok(file) if in_scope(&file) => tests.push(format!("{runner_name}:{file}::{id}")),
            Err(_) if in_scope(&target.folder) => {
                let test_id = format!("{runner_name}:{}/::{id}", target.folder);
                new_holders.insert(test_id.clone(), candidates(target, &declared));
                tests.push(test_id);
            }
            _ => {}
        }
    }
    (tests, new_holders, failed)
}

fn candidates(target: &Target, declared: &[Declaration]) -> Vec<String> {
    let sources: Vec<String> = target.files.iter().filter(|f| target.declares(f) && f.ends_with(".swift")).cloned().collect();
    let named: Vec<String> = sources.iter().filter(|f| declared.iter().any(|d| &d.path == *f)).cloned().collect();
    if named.is_empty() { sources } else { named }
}

#[cfg(test)]
#[path = "place_listed_tests.rs"]
mod tests;
