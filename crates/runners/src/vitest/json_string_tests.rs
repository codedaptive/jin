use super::json_string::json_string;

type Row = (&'static str, &'static str, Option<(&'static str, &'static str)>);

#[test]
fn reads_one_json_string_and_decodes_its_escapes() {
    let rows: [Row; 24] = [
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
        ("lone surrogate", r#""\ud83d x""#, Some(("\u{FFFD} x", ""))),
        ("lone low", r#""\udc00""#, Some(("\u{FFFD}", ""))),
        ("high at end", r#""a\ud83d""#, Some(("a\u{FFFD}", ""))),
        ("high then letter", r#""\ud83dA""#, Some(("\u{FFFD}A", ""))),
        ("high then non-low escape", r#""\ud83d\u0041""#, Some(("\u{FFFD}A", ""))),
        ("high then literal scalar", r#""\ud83d😀""#, Some(("\u{FFFD}😀", ""))),
        ("high then pair", r#""\ud83d\ud83d\ude00""#, Some(("\u{FFFD}😀", ""))),
        ("high then bad hex", r#""\ud83d\uzzzz""#, None),
        ("escaped pair", r#""\ud83d\ude00""#, Some(("😀", ""))),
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
