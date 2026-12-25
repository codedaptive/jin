use super::RootAnswers;
use std::collections::HashMap;

pub(super) fn cached(
    memo: &mut HashMap<String, RootAnswers>, root: &str,
    select: fn(&mut RootAnswers) -> &mut Option<Result<String, String>>,
    ask: impl FnOnce() -> Result<String, String>,
) -> Result<String, String> {
    select(memo.entry(root.into()).or_default()).get_or_insert_with(ask).clone()
}

#[cfg(test)]
#[path = "cached_tests.rs"]
mod tests;
