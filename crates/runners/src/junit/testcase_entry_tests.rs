use super::testcase_entry::testcase_entry;
use super::xml_event::XmlEvent;
use crate::{TestEntry, TestOutcome};

fn attrs(pairs: &[(&str, &str)]) -> Vec<(String, String)> {
    pairs.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect()
}

fn open(name: &str, pairs: &[(&str, &str)]) -> XmlEvent {
    XmlEvent::Open { name: name.to_string(), attrs: attrs(pairs) }
}

fn close(name: &str) -> XmlEvent {
    XmlEvent::Close { name: name.to_string() }
}

fn text(t: &str) -> XmlEvent {
    XmlEvent::Text(t.to_string())
}

#[test]
fn a_case_with_no_children_passed_under_its_class_and_name() {
    let entry = testcase_entry(&attrs(&[("classname", "a.B"), ("name", "t")]), &[]);
    assert_eq!(entry, Ok(TestEntry::new("a.B.t", TestOutcome::Passed)));
}

#[test]
fn an_empty_or_missing_classname_leaves_the_name_alone() {
    assert_eq!(
        testcase_entry(&attrs(&[("classname", ""), ("name", "t")]), &[]),
        Ok(TestEntry::new("t", TestOutcome::Passed))
    );
    assert_eq!(testcase_entry(&attrs(&[("name", "t")]), &[]), Ok(TestEntry::new("t", TestOutcome::Passed)));
}

#[test]
fn a_case_with_no_name_is_an_error() {
    assert_eq!(
        testcase_entry(&attrs(&[("classname", "C")]), &[]),
        Err("a <testcase> has no name attribute".to_string())
    );
}

#[test]
fn a_failure_with_a_message_and_a_place() {
    let body = [open("failure", &[("message", "boom")]), text("trace\nmore"), close("failure")];
    let entry = testcase_entry(&attrs(&[("name", "t"), ("file", "src/a.py"), ("line", "12")]), &body);
    let expected = TestEntry {
        name: "t".to_string(),
        outcome: TestOutcome::Failed,
        place: Some("src/a.py:12".to_string()),
        message: Some("boom".to_string()),
        flaky: false,
    };
    assert_eq!(entry, Ok(expected));
}

#[test]
fn with_no_message_attribute_the_first_text_line_is_the_message() {
    let body = [open("error", &[("type", "E")]), text("\n   \n  first line  \nsecond\n"), close("error")];
    let entry = testcase_entry(&attrs(&[("name", "t"), ("file", "a.rb")]), &body).unwrap();
    assert_eq!(entry.outcome, TestOutcome::Failed);
    assert_eq!(entry.message, Some("first line".to_string()));
    assert_eq!(entry.place, Some("a.rb".to_string()));
}

#[test]
fn a_failure_with_no_words_has_no_message_and_no_place_without_a_file() {
    let body = [open("failure", &[("message", "  ")]), close("failure")];
    let entry = testcase_entry(&attrs(&[("name", "t"), ("line", "3")]), &body).unwrap();
    let expected =
        TestEntry { name: "t".to_string(), outcome: TestOutcome::Failed, place: None, message: None, flaky: false };
    assert_eq!(entry, expected);
}

#[test]
fn a_skipped_child_makes_it_skipped() {
    let body = [open("skipped", &[]), close("skipped")];
    assert_eq!(testcase_entry(&attrs(&[("name", "t")]), &body), Ok(TestEntry::new("t", TestOutcome::Skipped)));
}

#[test]
fn a_failure_wins_over_skipped_in_either_order() {
    let body = [open("skipped", &[]), close("skipped"), open("failure", &[("message", "m")]), close("failure")];
    assert_eq!(testcase_entry(&attrs(&[("name", "t")]), &body).unwrap().outcome, TestOutcome::Failed);
}

#[test]
fn output_and_properties_children_say_nothing() {
    let body = [
        open("properties", &[]),
        open("property", &[("name", "failure"), ("value", "x")]),
        close("property"),
        close("properties"),
        open("system-out", &[]),
        text("failure: not really"),
        close("system-out"),
        open("system-err", &[]),
        close("system-err"),
    ];
    assert_eq!(testcase_entry(&attrs(&[("name", "t")]), &body), Ok(TestEntry::new("t", TestOutcome::Passed)));
}

#[test]
fn a_failure_nested_below_another_child_is_not_the_cases_failure() {
    let body = [open("system-out", &[]), open("failure", &[]), close("failure"), close("system-out")];
    assert_eq!(testcase_entry(&attrs(&[("name", "t")]), &body).unwrap().outcome, TestOutcome::Passed);
}

#[test]
fn a_flaky_failure_or_error_without_a_failure_is_a_flaky_pass() {
    let case = attrs(&[("classname", "a.B"), ("name", "t"), ("file", "src/B.java"), ("line", "9")]);
    let flaky_pass = |place: Option<&str>, message: Option<&str>| TestEntry {
        name: "a.B.t".to_string(),
        outcome: TestOutcome::Passed,
        place: place.map(str::to_string),
        message: message.map(str::to_string),
        flaky: true,
    };
    let rows: Vec<(&str, Vec<XmlEvent>, TestEntry)> = vec![
        (
            "the first flaky child's message",
            vec![
                open("flakyFailure", &[("message", "first try")]),
                close("flakyFailure"),
                open("flakyError", &[("message", "second try")]),
                close("flakyError"),
            ],
            flaky_pass(Some("src/B.java:9"), Some("first try")),
        ),
        (
            "a flaky error's first text line when its message has no words",
            vec![open("flakyError", &[("message", " ")]), text("\n  java.lang.IllegalStateException  \nat B\n"), close("flakyError")],
            flaky_pass(Some("src/B.java:9"), Some("java.lang.IllegalStateException")),
        ),
        (
            "a failure wins over a flaky failure",
            vec![
                open("flakyFailure", &[("message", "first try")]),
                close("flakyFailure"),
                open("failure", &[("message", "every try")]),
                close("failure"),
            ],
            TestEntry {
                name: "a.B.t".to_string(),
                outcome: TestOutcome::Failed,
                place: Some("src/B.java:9".to_string()),
                message: Some("every try".to_string()),
                flaky: false,
            },
        ),
        (
            "rerun children say nothing",
            vec![open("rerunFailure", &[("message", "again")]), close("rerunFailure"), open("rerunError", &[]), close("rerunError")],
            TestEntry::new("a.B.t", TestOutcome::Passed),
        ),
    ];
    for (label, body, expected) in rows {
        assert_eq!(testcase_entry(&case, &body), Ok(expected), "{label}");
    }
}
