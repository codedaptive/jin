// codechi:test zut
use crate::too_old::too_old;

#[test]
fn minimum_version() {
    for (version, expected) in [
        ("1.0.1 (x)", Some(false)),
        ("1.0.0", Some(true)),
        ("0.9.12", Some(true)),
        ("1.10.0", Some(false)),
        ("x", None),
    ] {
        assert_eq!(too_old(version), expected, "{version}");
    }
}
