use crate::Runners;
use cjin_cases::{JinConfig, TestCase};
use cjin_runner::root_key;

pub(crate) fn case_versions(runners: &dyn Runners, config: &JinConfig, case: &TestCase) -> (String, Option<Vec<(String, String)>>) {
    let Some(runner) = config.runner(&case.runner) else { return (root_key(""), None) };
    match runners.runner(&runner.kind).root_of(runner, case) {
        Some(root) => {
            let root = root_key(&root);
            let tools = runners.versions(runner, &root);
            (root, tools)
        }
        None => (root_key(""), None),
    }
}
