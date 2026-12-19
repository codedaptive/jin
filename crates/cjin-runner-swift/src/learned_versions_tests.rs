use super::common_version;

#[test]
fn all_roots_must_agree() {
    for (second, expected) in [
        (Some("Apple Swift version 6.0.3\n"), Some(vec![("swift".into(), "6.0.3".into())])),
        (Some("Swift version 6.0.4"), None),
        (Some("garbage"), None),
        (None, None),
    ] {
        let answers = [Some("Swift version 6.0.3"), second];
        assert_eq!(common_version(answers.into_iter()), expected, "{answers:?}");
    }
}
