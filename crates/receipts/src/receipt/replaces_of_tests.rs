use super::replaces_of;

#[test]
fn replaces_of_reads_the_named_ids_or_none() {
    let rows: [(&str, &str, Vec<String>); 6] = [
        ("two ids", r#"{"id":"a","replaces":["0123456789abcdef","fedcba9876543210"]}"#,
            vec!["0123456789abcdef".into(), "fedcba9876543210".into()]),
        ("empty list", r#"{"id":"a","replaces":[]}"#, vec![]),
        ("absent", r#"{"id":"a","outcome":{"verdict":"proven"}}"#, vec![]),
        ("not a list", r#"{"id":"a","replaces":"0123456789abcdef"}"#, vec![]),
        ("not strings", r#"{"id":"a","replaces":[1,2]}"#, vec![]),
        ("not JSON", "{ half", vec![]),
    ];
    for (case, text, expected) in rows {
        assert_eq!(replaces_of(text.as_bytes()), expected, "{case}");
    }
}
