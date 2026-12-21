use crate::select::Selection;
use cjin_cases::{RunnerConfig, TestCase};
use cjin_store::Receipt;
use std::collections::BTreeSet;

pub(crate) fn unheld_picks(
    runners: &[RunnerConfig], receipt: &Receipt, picked: &Selection, is_test: impl Fn(&str) -> bool,
) -> Vec<String> {
    let mut ids: BTreeSet<_> = picked.ids.keys().collect();
    let mut files: BTreeSet<_> = picked.files.keys().chain(picked.uncertain.keys()).filter(|f| is_test(f)).collect();
    for held in &receipt.tests {
        ids.remove(&held.test);
        if files.is_empty() {
            if ids.is_empty() {
                break;
            }
            continue;
        }
        if let Some(case) = runners.iter().find_map(|runner| TestCase::parse(&held.test, runner)) {
            files.remove(&case.file());
        }
    }
    ids.extend(files);
    ids.into_iter().cloned().collect()
}
