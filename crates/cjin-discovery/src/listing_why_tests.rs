// codechi:test zut
use crate::Refused;

#[test]
fn listing_why_rows() {
    let refused = Refused {
        whole: vec!["py:ab: y".into(), "py:a: x".into(), "py:f: x".into()],
        faulted: vec![("py:f".into(), "f tool is missing\ntool fault: tool-missing; slower path: install it".into())],
        ..Default::default()
    };
    let rows = [
        ("py:a", "py:a: x"),
        ("py:ab", "py:ab: y"),
        ("py:c", "py:c: its listing failed"),
        ("py:f", "py:f: x"),
    ];
    let more_refused = Refused {
        whole: vec!["py:a:b: y".into(), "py:tests/ab: y".into()],
        faulted: vec![
            ("py:f".into(), "f tool is missing\ntool fault: tool-missing; slower path: install it".into()),
            ("py:e".into(), "".into()),
        ],
        ..Default::default()
    };
    let more_rows = [
        ("py:a", "py:a: its listing failed"),
        ("py:tests/a", "py:tests/a: its listing failed"),
        ("py:f", "py:f: f tool is missing\ntool fault: tool-missing; slower path: install it"),
        ("py:e", "py:e: its listing failed"),
    ];
    let mut failures = Vec::new();
    for (refused, rows) in [(&refused, &rows[..]), (&more_refused, &more_rows[..])] {
        for (source, expected) in rows {
            let actual = refused.listing_why(source);
            if actual != *expected {
                failures.push(format!("{source}: expected {expected:?}, got {actual:?}"));
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
