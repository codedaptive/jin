use cjin_cases::TestCase;
use std::collections::BTreeSet;

type Group = (Vec<(TestCase, Vec<String>)>, Vec<Option<i64>>);

pub(crate) fn split_saved(
    cases: Vec<(TestCase, Vec<String>)>, estimates: Vec<Option<i64>>, saved: &BTreeSet<String>,
) -> [Group; 2] {
    let mut groups = [Group::default(), Group::default()];
    for (entry, estimate) in cases.into_iter().zip(estimates) {
        let (cases, durations) = &mut groups[usize::from(saved.contains(&entry.0.id))];
        cases.push(entry);
        durations.push(estimate);
    }
    groups
}

#[cfg(test)]
#[path = "split_saved_tests.rs"]
mod tests;
