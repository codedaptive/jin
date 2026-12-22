// codechi:test zut
use crate::old_version::old_version;

#[test]
fn old_version_answers() {
    let cases = [
        ("old partial rebuilding", r#"{"version":"1.0.0","layerBuild":{"state":"partial"},"rebuildInProgress":true}"#, Some("1.0.0")),
        ("old unknown layer", r#"{"version":"0.9.12","layerBuild":{"state":"building"}}"#, Some("0.9.12")),
        ("old uninitialized", r#"{"version":"1.0.0","initialized":false}"#, Some("1.0.0")),
        ("current partial", r#"{"version":"1.1.6","layerBuild":{"state":"partial"}}"#, None),
        ("unparseable version", r#"{"version":"x"}"#, None),
        ("missing version", r#"{"initialized":true}"#, None),
        ("numeric version", r#"{"version":1}"#, None),
        ("not json", "not json", None),
    ];
    let mut failures = Vec::new();
    for (name, stdout, expected) in cases {
        let actual = old_version(stdout);
        if actual.as_deref() != expected {
            failures.push(format!("{name}: expected {expected:?}, got {actual:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
