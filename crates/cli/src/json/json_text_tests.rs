use super::{json_text, JsonValue};

fn s(text: &str) -> JsonValue {
    JsonValue::Str(text.to_string())
}

#[test]
fn scalars_are_written_bare() {
    assert_eq!(json_text(&JsonValue::Null), "null");
    assert_eq!(json_text(&JsonValue::Bool(true)), "true");
    assert_eq!(json_text(&JsonValue::Bool(false)), "false");
    assert_eq!(json_text(&JsonValue::Int(0)), "0");
    assert_eq!(json_text(&JsonValue::Int(-42)), "-42");
    assert_eq!(json_text(&JsonValue::Int(9_223_372_036_854_775_807)), "9223372036854775807");
}

#[test]
fn finite_numbers_are_written_as_rust_shows_them() {
    let rows: [(f64, &str); 5] =
        [(100.0, "100"), (2.5, "2.5"), (-0.25, "-0.25"), (0.0, "0"), (1e21, "1000000000000000000000")];
    for (value, expected) in rows {
        assert_eq!(json_text(&JsonValue::Num(value)), expected, "Num({value:?})");
    }
}

#[test]
fn string_escapes_quote_backslash_and_short_controls() {
    assert_eq!(json_text(&s("a\"b\\c")), r#""a\"b\\c""#);
    assert_eq!(json_text(&s("\n\r\t")), r#""\n\r\t""#);
    assert_eq!(json_text(&s("\u{0008}\u{000c}")), r#""\b\f""#);
}

#[test]
fn other_controls_are_lowercase_u_escapes() {
    assert_eq!(json_text(&s("\u{0001}")), r#""\u0001""#);
    assert_eq!(json_text(&s("\u{001b}\u{001f}\u{0000}")), r#""\u001b\u001f\u0000""#);
}

#[test]
fn non_ascii_and_printables_are_written_as_is() {
    assert_eq!(json_text(&s("\"a\n\u{0001}é")), r#""\"a\n\u0001é""#);
    assert_eq!(json_text(&s("≈ 🌱 / \u{007f} ")), "\"≈ 🌱 / \u{007f} \"");
}

#[test]
fn arrays_and_objects_are_compact() {
    assert_eq!(json_text(&JsonValue::Arr(vec![])), "[]");
    assert_eq!(json_text(&JsonValue::Obj(vec![])), "{}");
    let arr = JsonValue::Arr(vec![JsonValue::Int(1), s("x"), JsonValue::Null]);
    assert_eq!(json_text(&arr), r#"[1,"x",null]"#);
}

#[test]
fn nested_objects_keep_the_given_key_order() {
    let v = JsonValue::Obj(vec![
        ("z".to_string(), JsonValue::Int(1)),
        (
            "a".to_string(),
            JsonValue::Obj(vec![
                ("y".to_string(), JsonValue::Bool(true)),
                ("b".to_string(), JsonValue::Arr(vec![JsonValue::Obj(vec![("k\"".to_string(), s("v"))])])),
            ]),
        ),
        ("m".to_string(), JsonValue::Null),
    ]);
    assert_eq!(json_text(&v), r#"{"z":1,"a":{"y":true,"b":[{"k\"":"v"}]},"m":null}"#);
}
