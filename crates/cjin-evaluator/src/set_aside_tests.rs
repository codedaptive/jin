// codechi:test zut
use super::set_aside;
use std::collections::BTreeSet;

#[test]
fn build_output_is_set_aside_only_without_tracked_inputs() {
    let cases: &[(&str, &[&str], bool)] = &[
        ("target/debug/x", &[], true),
        ("crates/a/target/", &["crates/a/target/fixture.txt"], false),
        ("crates/a/target/fixture.txt", &["crates/a/target/fixture.txt"], false),
        ("crates/a/target/", &[], true),
        ("src/main.rs", &[], false),
    ];
    for &(path, tracked, expected) in cases {
        let tracked: BTreeSet<String> = tracked.iter().map(|s| (*s).to_string()).collect();
        assert_eq!(set_aside(path, &tracked), expected, "{path}");
    }
}
