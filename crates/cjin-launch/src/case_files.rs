use cjin_cases::TestCase;
use std::collections::BTreeMap;

pub(crate) fn case_files(cases: &[(TestCase, Vec<String>)]) -> BTreeMap<String, String> {
    cases.iter().map(|(case, _)| (case.id.clone(), case.file())).collect()
}
