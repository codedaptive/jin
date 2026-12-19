// codechi:test zut
use super::*;
use std::collections::BTreeMap;

#[test]
fn root_untracked_follows_only_the_roots_inputs() {
    let own = BTreeMap::from([("app/local".into(), "app".into())]);
    let sibling = BTreeMap::from([("dep/input".into(), "dep".into())]);
    let both = BTreeMap::from([("app/z".into(), "app".into()), ("app/a".into(), "app".into())]);
    for (case, files, edges, expected) in [
        ("own", own.clone(), BTreeSet::new(), Some(("app reads app/local", ["app/local".into()].into()))),
        ("own first", own, [0].into(), Some(("app reads app/local", ["app/local".into(), "dep/input".into()].into()))),
        ("sibling", BTreeMap::new(), BTreeSet::new(), None),
        ("dependency", BTreeMap::new(), [0].into(), Some(("dep reads dep/input", ["dep/input".into()].into()))),
        ("held", sibling.clone(), BTreeSet::new(), Some(("dep reads dep/input", ["dep/input".into()].into()))),
        ("two files", both, BTreeSet::new(), Some(("app reads app/a", ["app/a".into(), "app/z".into()].into()))),
    ] {
        let units = UnitsUntracked {
            manifests: vec!["/dep/Cargo.toml".into(), "/app/Cargo.toml".into()],
            edges: vec![BTreeSet::new(), edges],
            files: vec![sibling.clone(), files],
        };
        let found = units.for_root(Path::new("/app/Cargo.toml"));
        assert_eq!(found.as_ref().map(|(msg, _)| msg.split(',').next().unwrap()), expected.as_ref().map(|e| e.0), "{case}");
        assert_eq!(found.map(|(_, names)| names), expected.map(|(_, names)| names), "{case}");
    }
}
