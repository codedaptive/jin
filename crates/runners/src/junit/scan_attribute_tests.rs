use super::scan_attribute::scan_attribute;

/// `scan_attribute` on the attribute at byte `start` of `text`, as `scan_open_tag` gives it the rest of its tag.
fn scan(text: &str, start: usize) -> Result<((String, String), usize), String> {
    scan_attribute(&text[start..], start)
}

fn pair(name: &str, value: &str) -> (String, String) {
    (name.to_string(), value.to_string())
}

#[test]
fn reads_a_double_quoted_value() {
    assert_eq!(scan(r#"<a name="x" b='y'>"#, 3), Ok((pair("name", "x"), 11)));
}

#[test]
fn reads_a_single_quoted_value_holding_a_double_quote() {
    assert_eq!(scan(r#"<a b='say "hi"'>"#, 3), Ok((pair("b", "say \"hi\""), 15)));
}

#[test]
fn allows_space_around_the_equals_sign() {
    assert_eq!(scan(r#"<a b = "v">"#, 3), Ok((pair("b", "v"), 10)));
}

#[test]
fn decodes_entities_in_the_value() {
    assert_eq!(scan(r#"<a m="1 &lt; 2">"#, 3), Ok((pair("m", "1 < 2"), 15)));
}

#[test]
fn an_unterminated_value_is_an_error() {
    let err = scan(r#"<a name="trunc"#, 3).unwrap_err();
    assert_eq!(err, "unterminated value of attribute name at byte 8");
}

#[test]
fn an_unquoted_value_is_an_error() {
    assert_eq!(scan("<a b=v>", 3), Err("attribute b has an unquoted value at byte 5".to_string()));
}

#[test]
fn a_name_with_no_value_is_an_error() {
    assert_eq!(scan("<a b>", 3), Err("attribute b has no value at byte 3".to_string()));
}

#[test]
fn a_bad_name_is_an_error() {
    assert_eq!(scan(r#"<a 1b="v">"#, 3), Err("bad attribute name \"1b\" at byte 3".to_string()));
}

#[test]
fn a_less_than_in_the_value_is_an_error() {
    assert_eq!(scan(r#"<a b="<">"#, 3), Err("a '<' in the value of attribute b at byte 6".to_string()));
}

#[test]
fn a_bad_entity_in_the_value_is_an_error() {
    assert_eq!(scan(r#"<a b="&x;">"#, 3), Err("unknown entity &x; at byte 6".to_string()));
}
