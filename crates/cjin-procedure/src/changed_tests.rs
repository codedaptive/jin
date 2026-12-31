use crate::changed_files::changed_files;
use crate::scope::Scope;
use cjin_cases::TestCase;
use std::collections::{BTreeMap, BTreeSet};

pub(crate) fn changed_tests(scope: &Scope, cases: &[(TestCase, Vec<String>)], files: &BTreeMap<&str, &str>) -> BTreeSet<String> {
    let changed = changed_files(scope);
    cases.iter()
        .filter(|(case, _)| changed.contains(files.get(case.id.as_str()).map_or_else(|| case.file(), |file| file.to_string()).as_str()))
        .map(|(case, _)| case.id.clone())
        .collect()
}
