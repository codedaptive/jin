mod without_level {
    use crate::{without_level::without_level, Declared};
    use cjin_cases::{RunnerConfig, ZoneConfig};
    use cjin_nodes::Tree;
    use std::collections::{BTreeMap, BTreeSet};

    #[test]
    fn candidates() {
        let levels = ["zut".into(), "zit".into(), "rit".into()];
        let zones = [ZoneConfig { name: "a".into(), paths: vec!["a".into()], shared: false }];
        let files = ["a/test.py", "top/x.py", "top/y.py", "top/known.py", "top/cold.py", "top/missing.py",
            "top/sparse/test.py", "top/x.txt"].map(String::from);
        let runners = [RunnerConfig { name: "py".into(), kind: "pytest".into(), roots: vec!["top".into(), "a".into()], program: None }];
        let kept = BTreeMap::from([("top/x.py".into(), Declared::Undeclared), ("top/y.py".into(), Declared::Unlisted("unit".into()))]);
        for (zone, depth, expected) in [(false, 2, kept), (true, 2, BTreeMap::new()), (false, 3, BTreeMap::new())] {
            let read = |paths| {
                assert!(!zone && depth == 2);
                assert_eq!(paths, BTreeSet::from(["top/x.py".into(), "top/y.py".into(), "top/known.py".into()]));
                Ok(BTreeMap::from([
                    ("top/x.py".into(), Declared::Undeclared), ("top/y.py".into(), Declared::Unlisted("unit".into())),
                    ("top/known.py".into(), Declared::Listed("zit".into())),
                ]))
            };
            let got = without_level(&Tree::build(&levels[..depth], &zones, &files), zone, &|f| f != "top/cold.py",
                &BTreeSet::from(["top/missing.py".into()]), &BTreeSet::from(["top/sparse".into()]), &runners, &read);
            assert_eq!(got, Ok(expected), "zone={zone}, levels={depth}");
        }
    }
}
