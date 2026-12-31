// codechi:test zut
use super::noted;
use cjin_cases::{TestCase, TestKind};
use cjin_runner::{Ending, RunError};
use std::collections::BTreeMap;
use std::sync::Mutex;
use std::time::Instant;

#[test]
fn only_a_fatal_or_unfinished_notes_when_each_case_of_its_unit_came_back() {
    let case = |id: &str| TestCase { id: id.into(), runner: "p".into(), kind: TestKind::Pytest { node: id.into() } };
    let (a, b) = (case("a"), case("b"));
    let returned = Mutex::new(BTreeMap::new());
    assert_eq!(noted(&returned, &[&a], Ok::<_, RunError>(1)), Ok(1));
    let partial = RunError::from(Ending::Partial);
    assert_eq!(noted::<()>(&returned, &[&a], Err(partial.clone())), Err(partial));
    assert!(returned.lock().unwrap().is_empty());
    let before = Instant::now();
    let error = RunError::from(Ending::Fatal("4:x".into()));
    assert_eq!(noted::<()>(&returned, &[&a, &b], Err(error.clone())), Err(error));
    let after = Instant::now();
    let returned = returned.into_inner().unwrap();
    assert_eq!(returned.keys().map(String::as_str).collect::<Vec<_>>(), ["a", "b"]);
    assert!(returned.values().all(|at| (before..=after).contains(at)));
}
