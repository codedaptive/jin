use crate::left_out_root::left_out_root;
use cjin_cases::RunnerConfig;
use std::collections::BTreeSet;

pub(crate) fn split_roots(
    runners: &[RunnerConfig], left_out: &BTreeSet<String>, folders: &BTreeSet<String>,
) -> (Vec<RunnerConfig>, Vec<String>) {
    let mut named = Vec::new();
    let present = runners.iter().map(|runner| {
        let (kept, gone): (Vec<_>, Vec<_>) = runner.roots.iter().cloned().partition(|root| !left_out_root(&root.path, left_out, folders));
        named.extend(gone.iter().map(|root| cjin_cases::source_key(&runner.name, &root.path)));
        RunnerConfig { roots: kept, ..runner.clone() }
    }).collect();
    (present, named)
}
