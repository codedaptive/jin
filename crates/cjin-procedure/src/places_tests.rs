use crate::places::places;
use crate::Declared;
use cjin_cases::ZoneConfig;
use cjin_nodes::Tree;

#[test]
fn places_are_the_nodes_and_levels_prove_runs_a_file_at() {
    let zones = ["a", "b"].map(|name| ZoneConfig { name: name.into(), paths: vec![name.into()], shared: false });
    let files = ["a/x.rs", "b/y.rs", "c/z.rs"].map(String::from);
    let tree = Tree::build(&["zut", "zit", "rit"].map(String::from), &zones, &files);
    let listed = |word: &str| Declared::Listed(word.into());
    for (label, file, declared, expected) in [
        ("lowest level in a zone", "a/x.rs", listed("zut"), vec![("zone:a", "zut")]),
        ("second level in a zone", "a/x.rs", listed("zit"), vec![("zone:a", "zit")]),
        ("another zone", "b/y.rs", listed("zut"), vec![("zone:b", "zut")]),
        ("repository level in a zone", "a/x.rs", listed("rit"), vec![("repo", "rit")]),
        ("repository level in no zone", "c/z.rs", listed("rit"), vec![("repo", "rit")]),
        ("zone level in no zone", "c/z.rs", listed("zut"), vec![]),
        ("undeclared in a zone", "a/x.rs", Declared::Undeclared, vec![("zone:a", "zut"), ("repo", "rit")]),
        ("undeclared in no zone", "c/z.rs", Declared::Undeclared, vec![("repo", "rit")]),
        ("unlisted", "a/x.rs", Declared::Unlisted("other".into()), vec![("zone:a", "zut"), ("repo", "rit")]),
        ("empty folder in a zone", "a/empty/", Declared::Undeclared, vec![("zone:a", "zut"), ("repo", "rit")]),
    ] {
        let found = places(&tree, file, &declared);
        assert_eq!(found.iter().map(|(node, level)| (node.as_str(), level.as_str())).collect::<Vec<_>>(), expected, "{label}");
    }
}
