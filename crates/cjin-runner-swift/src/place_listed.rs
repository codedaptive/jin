use crate::{owner_and_name, place_among, placed::Placed, Target};
use cjin_cases::path_within;
use cjin_ting::{Declaration, Ting, TingError};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Mutex;

pub(crate) fn place_listed(
    ting: Option<&dyn Ting>, runner_name: &str, root: &str, targets: &[Target], ours: &[(&str, &Target)],
    placed: &Mutex<Placed>, left_out: &dyn Fn(&str) -> bool,
) -> (Vec<String>, BTreeMap<String, Vec<String>>, Option<TingError>) {
    let mut found = BTreeMap::new();
    let failed = ting.and_then(|ting| {
        for target in targets {
            let names: BTreeSet<String> = ours.iter().filter(|(_, t)| t.name == target.name)
                .filter_map(|(id, t)| owner_and_name(&t.module, id).map(|(_, name)| name)).collect();
            if names.is_empty() {
                continue;
            }
            match crate::once::once(placed, (target.folder.clone(), names.clone()), || {
                ting.declared_all(&names.into_iter().collect::<Vec<_>>(), &target.folder, cjin_runner::ting_wait_end(None))
                    .and_then(|answer| cjin_runner::ting_failed_name(&answer).map_or(Ok(answer), Err))
            }) {
                Ok(answer) => {
                    found.insert(target.name.as_str(), answer);
                }
                Err(error) if cjin_runner::ting_passed_over(&error, left_out) => continue,
                Err(error) => return Some(error),
            }
        }
        None
    });
    let mut tests = Vec::new();
    let mut new_holders = BTreeMap::new();
    let in_scope = |path: &str| path_within(root, path) || path_within(path, root);
    for &(id, target) in ours {
        let name = owner_and_name(&target.module, id).map(|(_, name)| name).unwrap_or_default();
        let declared: Vec<Declaration> = found.get(target.name.as_str()).and_then(|f| f.get(&name)).and_then(|r| r.as_ref().ok())
            .into_iter().flatten().filter(|d| target.declares(&d.path)).cloned().collect();
        match place_among(&declared, &target.module, id, &target.folder) {
            Ok(file) if in_scope(&file) => tests.push(format!("{runner_name}:{file}::{id}")),
            Err(_) if in_scope(&target.folder) => {
                let test_id = format!("{runner_name}:{}/::{id}", target.folder);
                let paths: BTreeSet<_> = declared.into_iter().map(|d| d.path).collect();
                let holders = if paths.len() == 1 { paths.into_iter().collect() } else { target.files.clone() };
                new_holders.insert(test_id.clone(), holders);
                tests.push(test_id);
            }
            _ => {}
        }
    }
    (tests, new_holders, failed)
}

#[cfg(test)]
#[path = "place_listed_tests.rs"]
mod tests;
