// codechi:test zut
use super::depends_on;

#[test]
fn independence_requires_known_sources_for_the_receipt_node_and_level() {
    let wants = [
        (("zone:b".into(), "zut".into()), ["py:b".into()].into()),
        (("zone:c".into(), "zut".into()), Default::default()),
    ].into();
    for (node, level, source, related, expected) in [
        ("zone:b", "zut", "py:a", false, false),
        ("zone:b", "zit", "py:a", false, true),
        ("zone:d", "zut", "py:a", false, true),
        ("zone:c", "zut", "py:a", false, false),
        ("zone:b", "zut", "py:b", false, true),
        ("zone:b", "zut", "py:a", true, true),
    ] {
        assert_eq!(depends_on(&wants, node, level, source, related), expected, "{node} {level} {source} related={related}");
    }
}
