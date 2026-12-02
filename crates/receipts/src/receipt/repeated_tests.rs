use super::{Number, Repeated};

#[test]
fn its_json_is_tagged_receipt_or_claim() {
    let rows = [
        ("receipt", Repeated::Receipt("0123456789abcdef".into()), r#"{"receipt":"0123456789abcdef"}"#),
        (
            "claim",
            Repeated::Claim(Number { name: "rss".into(), value: 300.0, unit: "MiB".into() }),
            r#"{"claim":{"name":"rss","unit":"MiB","value":300.0}}"#,
        ),
    ];
    for (case, repeated, text) in rows {
        assert_eq!(serde_json::to_value(&repeated).unwrap().to_string(), text, "{case}");
        assert_eq!(serde_json::from_str::<Repeated>(text).unwrap(), repeated, "{case}");
    }
}
