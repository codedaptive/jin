use cjin_cases::{folders_between, path_within, RunnerConfig};
use std::collections::BTreeSet;

pub(crate) fn folder_prefixes(runners: &[RunnerConfig], files: &[&String]) -> Vec<String> {
    let mut prefixes = BTreeSet::new();
    for runner in runners.iter().filter(|runner| runner.kind == "swift") {
        for root in &runner.roots {
            for &file in files.iter().filter(|file| path_within(&root.path, file)) {
                prefixes.extend(folders_between(&root.path, file).into_iter()
                    .filter(|folder| !folder.is_empty() && folder != file)
                    .map(|folder| format!("{}:{folder}/::", runner.name)));
            }
        }
    }
    prefixes.into_iter().collect()
}
