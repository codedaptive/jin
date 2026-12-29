// codechi:test zut
use super::{test_kind, RunnerKinds};

#[test]
fn only_a_declared_nonempty_test_prefix_has_a_kind() {
    let kinds = RunnerKinds::from([
        ("rs".into(), "cargo".into()),
        ("".into(), "swift".into()),
        ("plain".into(), "swift".into()),
    ]);
    for (test, expected) in [
        ("rs:a/test/t::m", Some("cargo")),
        ("sw:x", None),
        ("plain", None),
        (":x", None),
        ("rs:a:b", Some("cargo")),
    ] {
        assert_eq!(test_kind(&kinds, test), expected, "{test}");
    }
}
