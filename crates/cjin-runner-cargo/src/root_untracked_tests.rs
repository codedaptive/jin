// codechi:test zut
use super::*;

#[test]
fn root_untracked_follows_only_the_roots_inputs() {
    let own = BTreeSet::from([String::from("app/local")]);
    let sibling = BTreeSet::from([String::from("dep/input")]);
    let both = BTreeSet::from([String::from("app/z"), String::from("app/a")]);
    for (case, files, edges, expected) in [
        ("own", own.clone(), BTreeSet::new(), Some(("app reads app/local", own))),
        ("sibling", BTreeSet::new(), BTreeSet::new(), None),
        ("dependency", BTreeSet::new(), [0].into(), Some(("dep reads dep/input", sibling.clone()))),
        ("two files", both.clone(), BTreeSet::new(), Some(("app reads app/a", both))),
    ] {
        let units = UnitsUntracked {
            manifests: vec!["/dep/Cargo.toml".into(), "/app/Cargo.toml".into()],
            packages: vec!["dep".into(), "app".into()],
            edges: vec![BTreeSet::new(), edges],
            files: vec![sibling.clone(), files],
        };
        let found = units.for_root(Path::new("/app/Cargo.toml"));
        assert_eq!(found.as_ref().map(|(msg, _)| msg.split(',').next().unwrap()), expected.as_ref().map(|e| e.0), "{case}");
        assert_eq!(found.map(|(_, names)| names), expected.map(|(_, names)| names), "{case}");
    }
}
