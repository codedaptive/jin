mod note_without_level {
    use crate::{note_without_level::note_without_level, Declared};
    use std::collections::{BTreeMap, BTreeSet};

    #[test]
    fn findings_once() {
        let candidates = BTreeMap::from([("x.py".into(), Declared::Undeclared), ("y.py".into(), Declared::Unlisted("unit".into()))]);
        let one = "1 test was left out: it declares no listed level and has no level to run at.";
        let two = "2 tests were left out: they declare no listed level and have no level to run at.";
        let x = "x.py declares no level and lies in no zone, and jin.toml's levels have no level above the zones, so it has no \
            level to run at and is left out. Fix one of two ways: add its path to the zone whose code it tests (paths = [..., \
            \"x.py\"] in that [[zone]] of jin.toml), or add a level above the zones to jin.toml's levels.";
        let y = "y.py declares level unit, which jin.toml does not list (levels: zut, zit), so it is read as no declaration \
            and runs at every level its place allows. Declare one of: zut, zit. It lies in no zone, and jin.toml's levels \
            have no level above the zones, so it has no level to run at and is left out. Fix one of two ways: add its path \
            to the zone whose code it tests (paths = [..., \"y.py\"] in that [[zone]] of jin.toml), or add a level above the \
            zones to jin.toml's levels.";
        let set = |names: &[&str]| names.iter().map(|name| name.to_string()).collect::<BTreeSet<String>>();
        let x_one: (&str, &[&str]) = ("x.py", &["py:x.py::a"]);
        let x_two: (&str, &[&str]) = ("x.py", &["py:x.py::a", "py:x.py::b"]);
        let y_one: (&str, &[&str]) = ("y.py", &["py:y.py::a"]);
        let lost = "rs:top/test/lost::works";
        for (label, listed, unplaced, prior, expected, after) in [
            ("nothing", vec![], vec![], vec![], vec![], vec![]),
            ("file already named", vec![x_one], vec![], vec!["x.py"], vec![], vec!["x.py"]),
            ("undeclared file", vec![x_one], vec![], vec![], vec![x, one], vec!["x.py"]),
            ("unlisted level", vec![y_one], vec![], vec![], vec![y, one], vec!["y.py"]),
            ("two files", vec![x_one, y_one], vec![], vec![], vec![x, y, two], vec!["x.py", "y.py"]),
            ("file with two tests", vec![x_two], vec![], vec![], vec![x, two], vec!["x.py"]),
            ("unplaced test", vec![], vec![lost], vec![], vec![one], vec![lost]),
            ("file and unplaced test", vec![x_one], vec![lost], vec![], vec![x, two], vec!["x.py", lost]),
            ("unplaced test already named", vec![], vec![lost], vec![lost], vec![], vec![lost]),
        ] {
            let listed: BTreeMap<_, _> = listed.into_iter().map(|(file, tests)| (file.to_string(), set(tests))).collect();
            let mut named = set(&prior);
            let mut findings = Vec::new();
            note_without_level(&listed, &set(&unplaced), &candidates, &["zut".into(), "zit".into()], &mut named, &mut findings);
            assert_eq!(findings, expected, "{label}");
            assert_eq!(named, set(&after), "{label}");
        }
    }
}
