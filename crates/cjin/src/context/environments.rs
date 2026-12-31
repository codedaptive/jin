use cjin_cases::JinConfig;
use cjin_evaluator::Evaluator;
use std::ffi::OsStr;

pub(super) fn environments(config: &JinConfig, evaluator: Evaluator, home: Option<&OsStr>) -> Evaluator {
    evaluator.with_isolation(&config.feedback.per_case).with_outside(&config.outside, home)
}
