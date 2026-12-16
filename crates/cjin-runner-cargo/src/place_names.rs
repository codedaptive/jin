//! What the names of a harness's tests and Ting's declarations of them say about where the tests are written.
use cjin_cases::{TestCase, TestKind};
use std::collections::{BTreeMap, BTreeSet};

/// Whether Ting's qualified name `qualified` names a method (`Owner::name`, its owner a type, named in upper camel
/// case), which no test can be, rather than a free function (`name`, or `module::name`).
pub(super) fn is_method(qualified: &str) -> bool {
    qualified.rsplit_once("::").and_then(|(owner, _)| owner.rsplit("::").next()).is_some_and(|owner| owner.starts_with(char::is_uppercase))
}

/// The test names of one harness's `cases` shared by more than one function in it (the k13 review): borne by more
/// than one of its tests, or declared, as `declared` says (by name, among the harness's files), in more than one file.
pub(super) fn shared_names(cases: &[&TestCase], declared: &BTreeMap<String, Vec<String>>) -> BTreeSet<String> {
    let mut count: BTreeMap<String, usize> = BTreeMap::new();
    for name in cases.iter().filter_map(|case| segment(case, 1)) {
        *count.entry(name).or_default() += 1;
    }
    let files = |name: &String| declared.get(name).map_or(0, |at| at.iter().collect::<BTreeSet<_>>().len());
    count.into_iter().filter(|(name, n)| *n > 1 || files(name) > 1).map(|(name, _)| name).collect()
}

/// The `depth`th name of `case`'s path from its end (1: the test's own name; 2: the module holding it), if any.
pub(super) fn segment(case: &TestCase, depth: usize) -> Option<String> {
    let TestKind::Cargo { name, .. } = &case.kind else { return None };
    let parts: Vec<&str> = name.split("::").collect();
    parts.len().checked_sub(depth).map(|at| parts[at].to_string())
}
