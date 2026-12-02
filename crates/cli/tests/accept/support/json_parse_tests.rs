use super::Json;

#[test]
fn reads_a_nested_object_in_order() {
    let json = Json::parse(r#" {"a": {"b": [1, -2.5e1, true, null]}, "s": "x\"y", "e": {}, "l": []} "#).unwrap();
    assert_eq!(
        json,
        Json::Obj(vec![
            (
                "a".into(),
                Json::Obj(vec![(
                    "b".into(),
                    Json::Arr(vec![Json::Num(1.0), Json::Num(-25.0), Json::Bool(true), Json::Null])
                )])
            ),
            ("s".into(), Json::Str("x\"y".into())),
            ("e".into(), Json::Obj(vec![])),
            ("l".into(), Json::Arr(vec![])),
        ])
    );
}

#[test]
fn reads_numbers() {
    assert_eq!(Json::parse("0").unwrap(), Json::Num(0.0));
    assert_eq!(Json::parse("540252").unwrap(), Json::Num(540252.0));
    assert_eq!(Json::parse("-0.5").unwrap(), Json::Num(-0.5));
    assert_eq!(Json::parse("1E3").unwrap(), Json::Num(1000.0));
}

#[test]
fn reads_escaped_member_names() {
    let json = Json::parse(r#"{"\u0061b": 1}"#).unwrap();
    assert_eq!(json.get("ab"), Some(&Json::Num(1.0)));
}

#[test]
fn trailing_text_is_an_error() {
    let err = Json::parse(r#"{"a": 1} x"#).unwrap_err();
    assert!(err.contains("trailing text"), "{err}");
}

#[test]
fn broken_text_is_an_error() {
    for text in ["", "{", r#"{"a"}"#, r#"{"a": }"#, "[1 2]", "{a: 1}", "tru", "-", "[1,]"] {
        assert!(Json::parse(text).is_err(), "{text:?} parsed");
    }
}
