use cjin_cases::{path_within, RunnerConfig};
use std::collections::BTreeSet;

pub(crate) fn walked_roots(
    runners: &[RunnerConfig], left_out: &BTreeSet<String>, folders: &BTreeSet<String>, scope: Option<&[String]>,
) -> Vec<String> {
    let (present, _) = crate::split_roots::split_roots(runners, left_out, folders);
    let in_scope = |root: &str| scope.is_none_or(|paths| paths.iter().any(|path| path_within(path, root) || path_within(root, path)));
    present.iter().flat_map(|runner| {
        let roots: BTreeSet<&str> = runner.roots.iter().map(|root| root.path.as_str()).filter(|root| in_scope(*root)).collect();
        roots.into_iter().map(move |root| cjin_cases::source_key(&runner.name, root))
    }).collect()
}
