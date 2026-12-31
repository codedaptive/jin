use cjin_cases::{JinConfig, TestCase};
use cjin_runner::Chain;

pub(crate) fn chain_of(config: &JinConfig, runners: &dyn crate::Runners, case: &TestCase) -> Chain {
    config.runner(&case.runner).map_or(Chain::NoChain, |runner| runners.runner(&runner.kind).chain(case))
}
