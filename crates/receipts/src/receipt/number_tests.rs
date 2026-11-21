use super::Number;

#[test]
fn its_json_is_name_unit_and_value() {
    let rows = [
        (
            "fraction",
            Number { name: "latency".into(), value: 12.5, unit: "ms".into() },
            r#"{"name":"latency","unit":"ms","value":12.5}"#,
        ),
        (
            "no unit",
            Number { name: "count".into(), value: 3.0, unit: String::new() },
            r#"{"name":"count","unit":"","value":3.0}"#,
        ),
    ];
    for (case, number, text) in rows {
        assert_eq!(serde_json::to_value(&number).unwrap().to_string(), text, "{case}");
        assert_eq!(serde_json::from_str::<Number>(text).unwrap(), number, "{case}");
    }
}
