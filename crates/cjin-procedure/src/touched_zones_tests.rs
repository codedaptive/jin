// codechi:test zut
use crate::touched_zones::touched_zones;
use cjin_cases::ZoneConfig;
use cjin_repo::FileStates;

#[test]
fn touched_zones_are_the_zones_holding_a_file_that_differs_from_the_base() {
    let zone = |name: &str, paths: &[&str]| ZoneConfig { name: name.into(), paths: paths.iter().map(|p| p.to_string()).collect() };
    let zones = [zone("a", &["a", "lib/a"]), zone("b", &["b"]), zone("c", &["c"])];
    let states = |files: &[(&str, &str)]| FileStates(files.iter().map(|(f, s)| (f.to_string(), s.to_string())).collect());
    let base = states(&[("a/x", "1"), ("b/x", "1"), ("c/x", "1"), ("Makefile", "1")]);
    for (label, now, above_zones, expected, root) in [
        ("nothing changed", states(&[("a/x", "1"), ("b/x", "1"), ("c/x", "1"), ("Makefile", "1")]), true, vec![], false),
        ("an edited file", states(&[("a/x", "1"), ("b/x", "2"), ("c/x", "1"), ("Makefile", "1")]), false, vec!["zone:b"], false),
        ("a new and a deleted file", states(&[("a/x", "1"), ("lib/a/y", "1"), ("b/x", "1"), ("Makefile", "1")]), false, vec!["zone:a", "zone:c"], false),
        ("a file in no zone", states(&[("a/x", "1"), ("b/x", "1"), ("c/x", "1"), ("Makefile", "2")]), false, vec![], false),
        ("a level above the zones takes in the repository node", states(&[("a/x", "2"), ("b/x", "1"), ("c/x", "1"), ("Makefile", "1")]), true, vec!["zone:a"], true),
    ] {
        assert_eq!(touched_zones(&zones, &now, &base, above_zones), (expected.into_iter().map(String::from).collect(), root), "{label}");
    }
}
