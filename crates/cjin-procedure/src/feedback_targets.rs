use crate::left_out_root::left_out_root;
use cjin_cases::RunnerConfig;
use std::collections::{BTreeMap, BTreeSet};

pub(crate) fn feedback_targets(
    runners: &[RunnerConfig], files: &BTreeSet<String>, left_out: &BTreeSet<String>, folders: &BTreeSet<String>,
) -> BTreeMap<String, BTreeSet<String>> {
    let mut wanted = BTreeMap::<String, BTreeSet<String>>::new();
    for runner in runners {
        for file in files.iter().filter(|file| runner.lists(file)) {
            let targets = wanted.entry(runner.name.clone()).or_default();
            if matches!(runner.kind.as_str(), "pytest" | "swift") {
                targets.insert(file.clone());
            } else {
                targets.extend(runner.roots.iter().filter(|root| cjin_cases::path_within(&root.path, file))
                    .map(|root| root.path.clone()));
            }
        }
    }
    wanted.retain(|_, targets| {
        targets.retain(|target| !left_out_root(target, left_out, folders));
        !targets.is_empty()
    });
    wanted
}
