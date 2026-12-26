use cjin_cases::{path_join, path_within, RunnerConfig};
use cjin_store::Inventories;
use std::collections::{BTreeMap, BTreeSet};

pub(crate) fn stored_held(
    db: &dyn Inventories,
    runners: &[RunnerConfig],
    place: &dyn Fn(&str) -> Result<super::placement::Placement, String>,
    known: &BTreeMap<String, (String, bool)>,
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
    let mut held = BTreeMap::<String, BTreeSet<String>>::new();
    for (test, (file, _)) in known {
        held.entry(file.clone()).or_default().insert(test.clone());
    }
    let mut unplaced = super::init_listed::Unplaced::new();
    for id in listed {
        match place(&id)? {
            Some((folder, holder)) if folder.ends_with('/') => unplaced.entry(folder).or_default().push((id, holder)),
            Some((file, _)) => { held.entry(file).or_default().insert(id); }
            None => {}
        }
    }
    Ok(super::held_tests::held_tests(path, &held, &unplaced))
}
