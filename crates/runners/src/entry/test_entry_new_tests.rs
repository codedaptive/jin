use super::{TestEntry, TestOutcome};

#[test]
fn new_sets_name_and_outcome_and_leaves_place_and_message_empty() {
    let entry = TestEntry::new("parse::reads_header", TestOutcome::Skipped);
    assert_eq!(entry.name, "parse::reads_header");
    assert_eq!(entry.outcome, TestOutcome::Skipped);
    assert_eq!(entry.place, None);
    assert_eq!(entry.message, None);
}

#[test]
fn new_takes_an_owned_name() {
    let entry = TestEntry::new(String::from("tests::it_works"), TestOutcome::Passed);
    assert_eq!(entry.name, "tests::it_works");
    assert_eq!(entry.outcome, TestOutcome::Passed);
}
