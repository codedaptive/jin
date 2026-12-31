// codechi:test zut
use super::pytest_versions;

#[test]
fn only_complete_version_pairs_are_known() {
    for (record, expected) in [
        (
            r#"{"python":"3.13.1","pytest":"8.3.4"}"#,
            Some(vec![("python".into(), "3.13.1".into()), ("pytest".into(), "8.3.4".into())]),
        ),
        (r#"{"python":"3.13.1"}"#, None),
        (r#"{"pytest":"8.3.4"}"#, None),
        (r#"{"python":"","pytest":"8.3.4"}"#, None),
        (r#"{"python":"3.13.1","pytest":""}"#, None),
        (r#"{"python":3,"pytest":"8.3.4"}"#, None),
        ("not json", None),
    ] {
        assert_eq!(pytest_versions(record), expected, "{record}");
    }
}
