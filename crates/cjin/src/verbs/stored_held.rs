use cjin_cases::{path_join, path_within, RunnerConfig};
use cjin_store::Inventories;
use std::collections::BTreeSet;

pub(crate) fn stored_held(
    db: &dyn Inventories,
    runners: &[RunnerConfig],
    place: &dyn Fn(&str) -> Result<Option<String>, String>,
    path: &str,
) -> Result<BTreeSet<String>, String> {
    let mut sources = BTreeSet::new();
    for runner in runners {
        for root in runner.roots.iter().filter(|root| path_within(&root.path, path)) {
            let mut folder = root.path.clone();
            sources.insert(format!("{}:{folder}", runner.name));
            for part in path[root.path.len()..].split('/').filter(|part| !part.is_empty()) {
                folder = path_join(&folder, part);
                sources.insert(format!("{}:{folder}", runner.name));
            }
        }
    }
    let mut listed = BTreeSet::new();
    for source in &sources {
        listed.extend(db.inventories_of(source)?.into_iter().flat_map(|inventory| inventory.tests));
    }
    let mut held = BTreeSet::new();
    for id in listed {
        if place(&id)?.as_deref() == Some(path) {
            held.insert(id);
        }
    }
    Ok(held)
}
