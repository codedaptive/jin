use super::is_separator;

#[test]
fn an_equals_sign_separates() {
    assert!(is_separator(b"a=b", 1));
}

#[test]
fn a_lone_colon_separates() {
    assert!(is_separator(b"KEY:value", 3));
    assert!(is_separator(b":x", 0));
}

#[test]
fn neither_half_of_a_double_colon_separates() {
    // `a::b`: the colons are bytes 1 and 2.
    assert!(!is_separator(b"a::b", 1));
    assert!(!is_separator(b"a::b", 2));
}

#[test]
fn other_bytes_do_not_separate() {
    assert!(!is_separator(b"a-b", 1));
    assert!(!is_separator(b"a.b", 1));
}
