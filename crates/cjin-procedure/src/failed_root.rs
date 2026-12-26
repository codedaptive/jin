use cjin_cases::{path_within, RunnerConfig, TestRoot};

pub(crate) fn failed_root<'a>(runner: &'a RunnerConfig, path: &str) -> Option<&'a TestRoot> {
    runner.roots.iter().filter(|root| path_within(&root.path, path)).max_by_key(|root| root.path.len())
        .filter(|root| root.failed.is_some())
}
