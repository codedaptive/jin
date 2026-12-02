use super::missing_for::missing_for;
use crate::{TestEntry, TestOutcome};

fn names(list: &[&str]) -> Vec<String> {
    list.iter().map(|name| (*name).to_string()).collect()
}

fn entries() -> Vec<TestEntry> {
    vec![TestEntry::new("kept", TestOutcome::Passed), TestEntry::new("skipped", TestOutcome::Skipped)]
}

#[test]
fn tests_on_the_last_list_that_did_not_run_are_missing_in_name_order() {
    let last = names(&["zeta", "kept", "alpha", "skipped"]);
    // A run that did not narrow ran whole and reports its missing tests.
    assert_eq!(missing_for(Some(&last), false, true, &entries()), names(&["alpha", "zeta"]));
}

#[test]
fn every_test_still_there_is_none_missing() {
    let last = names(&["kept", "skipped"]);
    assert_eq!(missing_for(Some(&last), false, true, &entries()), Vec::<String>::new());
}

#[test]
fn no_last_list_is_none_missing() {
    assert_eq!(missing_for(None, false, true, &entries()), Vec::<String>::new());
}

#[test]
fn a_run_narrowed_by_names_is_none_missing() {
    let last = names(&["alpha", "kept"]);
    assert_eq!(missing_for(Some(&last), true, true, &entries()), Vec::<String>::new());
}

#[test]
fn a_run_its_reader_did_not_decide_is_none_missing() {
    let last = names(&["alpha", "kept"]);
    assert_eq!(missing_for(Some(&last), false, false, &[]), Vec::<String>::new());
}
