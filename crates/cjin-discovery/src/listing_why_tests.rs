// codechi:test zut
use crate::Refused;

#[test]
fn listing_why_rows() {
    let refused = Refused {
        whole: vec!["py:ab: y".into(), "py:a: x".into()],
        ..Default::default()
    };
    let rows = [
        ("py:a", "py:a: x"),
        ("py:ab", "py:ab: y"),
        ("py:c", "py:c: its listing failed"),
    ];
    let mut failures = Vec::new();
    for (source, expected) in rows {
        let actual = refused.listing_why(source);
        if actual != expected {
            failures.push(format!("{source}: expected {expected:?}, got {actual:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
