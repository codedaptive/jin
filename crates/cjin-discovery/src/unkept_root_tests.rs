// codechi:test zut
use crate::Refused;

#[test]
fn unkept_root_rows() {
    let refused = Refused {
        unkept: vec![("py:a".into(), "reason".into(), vec![])],
        ..Default::default()
    };
    let empty = Refused { ..Default::default() };
    let rows = [
        ("exact match", &refused, "py:a", true),
        ("longer source", &refused, "py:ab", false),
        ("other source", &refused, "py:b", false),
        ("empty", &empty, "py:a", false),
    ];
    let mut failures = Vec::new();
    for (name, refused, source, expected) in rows {
        let actual = refused.unkept_root(source);
        if actual != expected {
            failures.push(format!("{name}: expected {expected:?}, got {actual:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
