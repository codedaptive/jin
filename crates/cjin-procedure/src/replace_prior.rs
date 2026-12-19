use crate::prior::Prior;
use cjin_cases::TestCase;
use std::collections::BTreeMap;

pub(crate) fn replace_prior(prior: &BTreeMap<String, Prior>, to_run: &[(TestCase, Vec<String>)]) -> Vec<(String, Vec<String>)> {
    to_run.iter().filter_map(|(case, _)| {
        let keys = &prior.get(&case.id)?.keys;
        (!keys.is_empty()).then(|| (case.id.clone(), keys.clone()))
    }).collect()
}

#[cfg(test)]
#[path = "replace_prior_tests.rs"]
mod tests;
