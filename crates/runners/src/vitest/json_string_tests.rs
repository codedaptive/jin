use super::json_string::json_string;

/// Label, the input, the decoded string and what remains of the input after it (None when the string is bad).
type Row = (&'static str, &'static str, Option<(&'static str, &'static str)>);

#[test]
fn reads_one_json_string_and_decodes_its_escapes() {
    let rows: [Row; 16] = [
        ("plain", r#""packages/*""#, Some(("packages/*", ""))),
        ("quote", r#""a\"b""#, Some(("a\"b", ""))),
        ("backslash", r#""a\\b""#, Some(("a\\b", ""))),
        ("slash", r#""a\/b""#, Some(("a/b", ""))),
        ("backspace", r#""\b""#, Some(("\u{8}", ""))),
        ("form feed", r#""\f""#, Some(("\u{c}", ""))),
        ("newline", r#""\n""#, Some(("\n", ""))),
        ("carriage return", r#""\r""#, Some(("\r", ""))),
        ("tab", r#""\t""#, Some(("\t", ""))),
        ("e acute", r#""café""#, Some(("café", ""))),
        ("surrogate pair", r#""😀""#, Some(("😀", ""))),
        ("rest after the string", r#""a" : [1]"#, Some(("a", " : [1]"))),
        ("lone surrogate", r#""\ud83d x""#, None),
        ("unknown escape", r#""\q""#, None),
        ("unterminated", r#""abc"#, None),
        ("raw newline", "\"a\nb\"", None),
    ];
    let mut failures = Vec::new();
    for (label, input, expected) in rows {
        let mut chars = input.chars().peekable();
        let found = json_string(&mut chars).map(|text| (text, chars.collect::<String>()));
        let expected = expected.map(|(text, rest)| (text.to_string(), rest.to_string()));
        if found != expected {
            failures.push(format!("{label}: {found:?}, expected {expected:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
