// codechi:test zut
use super::escape_env_variable;

#[test]
fn a_variable_name_is_debug_escaped_and_cannot_hold_the_reason_separator() {
    for (name, escaped) in [("B", "B"), ("A; B", "A\\u{3b} B"), ("A\nB", "A\\nB"), ("A;B", "A;B")] {
        assert_eq!(escape_env_variable(name), escaped, "{name:?}");
    }
}
