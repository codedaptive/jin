use serde_json::error::Category;
use serde_json::Value;

use super::value_with_unique_keys;

#[test]
fn value_with_unique_keys_builds_serde_jsons_value_and_refuses_a_repeated_key() {
    let same = [
        ("objects nested in arrays", r#"[{"a":[{"b":{"c":1}}]},{"d":[]}]"#),
        ("floats", r#"{"x":1.25,"y":1e300,"z":-0.5,"w":0.30000000000000004}"#),
        ("negative ints", r#"[-1,-9223372036854775808]"#),
        ("u64 max", "18446744073709551615"),
        ("past u64", "18446744073709551616"),
        ("unicode escapes", r#"{"é":"😀\n"}"#),
        ("null", "null"),
        ("booleans", "[true,false]"),
        ("empty object", "{}"),
        ("empty array", "[]"),
        ("keys out of order", r#"{"b":1,"a":2,"A":3}"#),
    ];
    for (case, text) in same {
        let expected: Value = serde_json::from_str(text).unwrap();
        assert_eq!(value_with_unique_keys(text.as_bytes()).unwrap(), expected, "{case}");
    }
    let repeats = [
        ("top level", r#"{"a":1,"a":2}"#, "a"),
        ("nested object", r#"{"a":{"b":1,"b":1}}"#, "b"),
        ("object in an array", r#"[{"x":1},{"y":1,"y":2}]"#, "y"),
    ];
    for (case, text, key) in repeats {
        let error = value_with_unique_keys(text.as_bytes()).unwrap_err();
        assert_eq!(error.classify(), Category::Data, "{case}");
        assert!(error.to_string().contains(&format!("`{key}`")), "{case}: {error}");
    }
    let error = value_with_unique_keys(b"{ half").unwrap_err();
    assert_ne!(error.classify(), Category::Data, "syntax error");
}
