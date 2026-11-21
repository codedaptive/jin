use super::without_member;

#[test]
fn removes_the_first_member_and_the_comma_after_it() {
    assert_eq!(without_member(r#"{"saved": {"a": "}"}, "b": 1}"#, "saved").as_deref(), Some(r#"{"b": 1}"#));
}

#[test]
fn removes_a_middle_member_with_nested_brackets_and_braces_in_strings() {
    let text = r#"{"a": 1, "saved": {"x": [1, {"y": "{["}], "z": "q\"}"}, "b": 2}"#;
    assert_eq!(without_member(text, "saved").as_deref(), Some(r#"{"a": 1, "b": 2}"#));
}

#[test]
fn removes_the_last_member_and_the_comma_before_it() {
    assert_eq!(without_member(r#"{"a": 1, "saved": {"n": 3}}"#, "saved").as_deref(), Some(r#"{"a": 1}"#));
}

#[test]
fn removes_the_only_member() {
    assert_eq!(without_member(r#"{"saved": 7}"#, "saved").as_deref(), Some("{}"));
}

#[test]
fn keeps_a_pretty_printed_layout() {
    let text = "{\n  \"a\": 1,\n  \"saved\": {\n    \"runs\": 1\n  },\n  \"b\": [\n    2\n  ]\n}\n";
    let want = "{\n  \"a\": 1,\n  \"b\": [\n    2\n  ]\n}\n";
    assert_eq!(without_member(text, "saved").as_deref(), Some(want));
    let last = "{\n  \"a\": 1,\n  \"saved\": {\n    \"runs\": 1\n  }\n}";
    assert_eq!(without_member(last, "saved").as_deref(), Some("{\n  \"a\": 1\n}"));
}

#[test]
fn a_bare_value_member_is_removed_whole() {
    assert_eq!(without_member(r#"{"a": true, "saved": -12.5, "b": null}"#, "saved").as_deref(), Some(r#"{"a": true, "b": null}"#));
}

#[test]
fn none_when_the_key_is_only_nested_or_missing() {
    assert_eq!(without_member(r#"{"a": {"saved": 1}}"#, "saved"), None);
    assert_eq!(without_member(r#"{"a": "saved"}"#, "saved"), None);
    assert_eq!(without_member("{}", "saved"), None);
}

#[test]
fn none_for_text_that_is_not_an_object() {
    assert_eq!(without_member(r#"["saved"]"#, "saved"), None);
    assert_eq!(without_member("", "saved"), None);
}
