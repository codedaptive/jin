use super::{mark, SavedRun, Store, TestCase, Versions, WriteGate};
use std::collections::HashMap;

struct Group<'a> {
    runner: &'a str,
    root: String,
    tools: Option<Vec<(String, String)>>,
    indices: Vec<usize>,
    runs: Vec<SavedRun<'a>>,
}

pub(super) fn save_made_with<'a>(
    db: &dyn Store,
    runs: impl ExactSizeIterator<Item = (&'a TestCase, SavedRun<'a>)>,
    (latch, permit): WriteGate<'_>,
    versions: &Versions<'_>,
) -> Vec<String> {
    let mut ids = vec![String::new(); runs.len()];
    let mut positions = HashMap::new();
    let mut groups = Vec::new();
    for (index, (case, run)) in runs.enumerate() {
        let (root, tools) = versions(case);
        let runner = case.runner.as_str();
        let position = *positions.entry((runner, root.clone())).or_insert_with(|| {
            groups.push(Group { runner, root, tools: tools.clone(), indices: Vec::new(), runs: Vec::new() });
            groups.len() - 1
        });
        let group = &mut groups[position];
        if group.tools != tools {
            group.tools = None;
        }
        group.indices.push(index);
        group.runs.push(run);
    }
    for Group { runner, root, tools, indices, runs } in groups {
        match db.save_runs_made_with(&runs, runner, &root, tools.as_deref().unwrap_or_default()) {
            Ok(saved) => {
                for (index, id) in indices.into_iter().zip(saved) {
                    ids[index] = id;
                }
            }
            Err(error) => {
                mark(latch, permit, "save_runs_made_with", error);
                break;
            }
        }
    }
    ids
}

#[cfg(test)]
#[path = "save_made_with_tests.rs"]
mod tests;
