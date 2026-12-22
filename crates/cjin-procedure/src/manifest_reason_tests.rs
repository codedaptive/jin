// codechi:test zut
use crate::manifest_reason::manifest_reason;

#[test]
fn manifest_reason_follows_the_build_answer() {
    for (builds, expected) in [
        (Some(true), Some("its stored result was recorded before its runner read a/Cargo.toml, which changed")),
        (None, Some("Jin cannot tell whether its stored result read a/Cargo.toml, which changed")),
        (Some(false), None),
    ] {
        assert_eq!(manifest_reason(builds, "a/Cargo.toml").as_deref(), expected, "{builds:?}");
    }
}
