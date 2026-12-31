use super::RootAnswers;
use cjin_runner::StepFault;
use std::collections::HashMap;

pub(super) fn cached(
    memo: &mut HashMap<String, RootAnswers>, root: &str,
    select: fn(&mut RootAnswers) -> &mut Option<Result<String, StepFault>>,
    ask: impl FnOnce() -> Result<String, StepFault>,
) -> Result<String, StepFault> {
    select(memo.entry(root.into()).or_default()).get_or_insert_with(ask).clone()
}

#[cfg(test)]
#[path = "cached_tests.rs"]
mod tests;
