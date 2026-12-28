use cjin_cases::TestCase;
use std::collections::BTreeSet;

pub(crate) fn changed_tests_first(to_run: &mut Vec<(TestCase, Vec<String>)>, estimates: &mut Vec<Option<i64>>, first: &BTreeSet<String>) {
    let (mut front, back): (Vec<_>, Vec<_>) = to_run.drain(..).zip(estimates.drain(..)).partition(|((case, _), _)| first.contains(&case.id));
    front.extend(back);
    (*to_run, *estimates) = front.into_iter().unzip();
}
