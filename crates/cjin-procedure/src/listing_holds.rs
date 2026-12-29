use cjin_cases::{own_root, path_within, source_key, RunnerConfig};
use cjin_discovery::path_of;

pub(crate) fn listing_holds(runner: &RunnerConfig, target: &str, test: &str) -> bool {
    let own = own_root(std::slice::from_ref(runner), &source_key(&runner.name, test));
    path_within(target, test) && path_of(&own).is_some_and(|root| path_within(root, target))
}
