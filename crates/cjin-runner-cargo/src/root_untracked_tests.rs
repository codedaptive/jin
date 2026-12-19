// codechi:test zut
use super::*;
use std::collections::BTreeMap;

#[test]
fn root_untracked_follows_only_the_roots_inputs() {
    let own = BTreeMap::from([("app/local".into(), "app".into())]);
    let sibling = BTreeMap::from([("dep/input".into(), "dep".into())]);
    let both = BTreeMap::from([("app/z".into(), "app".into()), ("app/a".into(), "app".into())]);
    for (case, files, edges, expected) in [
        ("own", own.clone(), BTreeSet::new(), ["app/local".into()].into()),
        ("own and dependency", own, [0].into(), ["app/local".into(), "dep/input".into()].into()),
        ("sibling", BTreeMap::new(), BTreeSet::new(), BTreeSet::new()),
        ("dependency", BTreeMap::new(), [0].into(), ["dep/input".into()].into()),
        ("held", sibling.clone(), BTreeSet::new(), ["dep/input".into()].into()),
        ("two files", both, BTreeSet::new(), ["app/a".into(), "app/z".into()].into()),
    ] {
        let units = UnitsUntracked {
            manifests: vec!["/dep/Cargo.toml".into(), "/app/Cargo.toml".into()],
            edges: vec![BTreeSet::new(), edges],
            files: vec![sibling.clone(), files],
        };
        assert_eq!(units.for_root(Path::new("/app/Cargo.toml")), expected, "{case}");
    }
}
