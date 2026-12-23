mod note_without_level {
    use crate::{note_without_level::note_without_level, Declared};
    use std::collections::{BTreeMap, BTreeSet};

    #[test]
    fn findings_once() {
        let candidates = BTreeMap::from([("x.py".into(), Declared::Undeclared), ("y.py".into(), Declared::Unlisted("unit".into()))]);
        let one = "1 test file was left out: it declares no listed level and has no level to run at.";
        let two = "2 test files were left out: they declare no listed level and have no level to run at.";
        let x = "x.py declares no level and lies in no zone, and jin.toml's levels have no level above the zones, so it has no \
            level to run at and is left out. Fix one of two ways: add its path to the zone whose code it tests (paths = [..., \
            \"x.py\"] in that [[zone]] of jin.toml), or add a level above the zones to jin.toml's levels.";
        let y = "y.py declares level unit, which jin.toml does not list (levels: zut, zit), so it is read as no declaration \
            and runs at every level its place allows. Declare one of: zut, zit. It lies in no zone, and jin.toml's levels \
            have no level above the zones, so it has no level to run at and is left out. Fix one of two ways: add its path \
            to the zone whose code it tests (paths = [..., \"y.py\"] in that [[zone]] of jin.toml), or add a level above the \
            zones to jin.toml's levels.";
        for (listed, prior, expected) in [
            (vec![], vec![], vec![]),
            (vec!["x.py"], vec!["x.py"], vec![]),
            (vec!["x.py"], vec![], vec![x, one]),
            (vec!["y.py"], vec![], vec![y, one]),
            (vec!["x.py", "y.py"], vec![], vec![x, y, two]),
        ] {
            let listed: BTreeSet<_> = listed.into_iter().map(String::from).collect();
            let mut named = prior.into_iter().map(String::from).collect();
            let mut findings = Vec::new();
            note_without_level(&listed, &candidates, &["zut".into(), "zit".into()], &mut named, &mut findings);
            assert_eq!(findings, expected, "{listed:?}");
            assert_eq!(named, listed);
        }
    }
}
