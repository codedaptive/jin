use crate::kept_listings::kept_listings;
use crate::path_of::path_of;
use cjin_cases::{own_root, path_within, RunnerConfig};
use cjin_repo::FileStates;
use cjin_store::Store;
use std::collections::BTreeMap;

pub(crate) fn unkept_roots<'a>(
    store: &dyn Store, states: &FileStates, configured: &[RunnerConfig], runners: &[RunnerConfig],
    nodes: impl IntoIterator<Item = &'a str>, overlaps: &dyn Fn(&str, &str) -> bool,
    parts: &dyn Fn(&str, &RunnerConfig, &str) -> Vec<String>,
) -> Result<BTreeMap<String, Vec<String>>, String> {
    let mut last = BTreeMap::new();
    for note in kept_listings(store)? {
        if note.why.is_empty() && !cjin_rows::never_equal(&note.code) {
            last.insert(note.source, note.code);
        } else {
            last.remove(&note.source);
        }
    }
    let mut current = BTreeMap::<_, Vec<_>>::new();
    for (source, code) in &last {
        let Some(at) = path_of(source) else { continue };
        if *code == states.code_hash(&[at.to_owned()]) {
            current.entry(own_root(configured, source)).or_default().push(at);
        }
    }
    let answered = |runner: &RunnerConfig, part: &str| {
        current.get(&own_root(configured, &cjin_cases::source_key(&runner.name, part))).into_iter().flatten()
            .any(|at| path_within(at, part))
    };
    let mut unkept = BTreeMap::new();
    for id in nodes {
        for runner in runners {
            for root in runner.roots.iter().filter(|root| overlaps(id, &root.path)) {
                if parts(id, runner, &root.path).iter().any(|part| !answered(runner, part)) {
                    unkept.entry(id.to_owned()).or_insert_with(Vec::new).push(cjin_cases::source_key(&runner.name, &root.path));
                }
            }
        }
    }
    Ok(unkept)
}
