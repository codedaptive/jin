// codechi:test zut
use crate::call_scope::call_scope;
use crate::Ask;
use cjin_cases::ZoneConfig;

#[test]
fn call_scope_is_the_paths_of_the_zones_the_call_visits() {
    let zone = |name: &str, paths: &[&str]| ZoneConfig { name: name.into(), paths: paths.iter().map(|p| p.to_string()).collect(), shared: false };
    let zones = [zone("a", &["a", "lib/a"]), zone("b", &["b"]), zone("c", &["c"])];
    let asked = |zone: Option<&str>, full: bool| Ask {
        level: "zut".into(), zone: zone.map(String::from), base: "HEAD".into(), commit: "HEAD".into(), include_ignored: false,
        plan: false, full, because: String::new(), jobs: 1, ..Ask::default()
    };
    let ids = |names: &[&str]| names.iter().map(|n| n.to_string()).collect::<Vec<_>>();
    let a_c = ids(&["zone:a", "zone:c"]);
    let b = ids(&["zone:b"]);
    let none: Vec<String> = Vec::new();
    for (label, ask, visited, expected) in [
        ("--zone before git names the change", asked(Some("a"), false), None, Some(Some(vec!["a", "lib/a"]))),
        ("--zone keeps its zone whatever was visited", asked(Some("b"), true), Some((a_c.as_slice(), true)), Some(Some(vec!["b"]))),
        ("a full call without --zone before git names the change is not yet known", asked(None, true), None, None),
        ("a full call after git names the change walks every root", asked(None, true), Some((a_c.as_slice(), false)), Some(None)),
        ("the repository node in scope walks every root", asked(None, false), Some((b.as_slice(), true)), Some(None)),
        ("a change-driven call keeps the zones it touches", asked(None, false), Some((a_c.as_slice(), false)), Some(Some(vec!["a", "lib/a", "c"]))),
        ("a change that touches no zone holds no root", asked(None, false), Some((none.as_slice(), false)), Some(Some(vec![]))),
        ("a change-driven call before git names the change is not yet known", asked(None, false), None, None),
    ] {
        assert_eq!(call_scope(&zones, &ask, visited), expected.map(|scope| scope.map(|paths| ids(&paths))), "{label}");
    }
}
