// codechi:test zut
mod unheld_picks {
    use crate::select::Selection;
    use crate::unheld_picks::unheld_picks;
    use cjin_cases::RunnerConfig;
    use cjin_store::{HeldTest, Receipt};

    #[test]
    fn only_unheld_ids_and_files_in_order() {
        let runners = [RunnerConfig { name: "py".into(), kind: "pytest".into(), roots: vec![], program: None }];
        let receipt = Receipt {
            node: "zone:a".into(), level: "zut".into(), code: "hash".into(), complete: false,
            files: Default::default(), outside: Default::default(), children: vec![],
            tests: vec![HeldTest { test: "py:a/test.py::one".into(), result: "r".into(), outcome: "pass".into() }],
        };
        for (ids, files, uncertain, expected) in [
            (vec!["py:a/test.py::one"], vec![], vec![], vec![]),
            (vec!["py:a/test.py::two"], vec![], vec![], vec!["py:a/test.py::two"]),
            (vec![], vec!["a/test.py"], vec![], vec![]),
            (vec![], vec!["a/new.py"], vec![], vec!["a/new.py"]),
            (vec![], vec![], vec!["a/test.py"], vec![]),
            (vec![], vec![], vec!["a/new.py"], vec!["a/new.py"]),
            (vec![], vec![], vec![], vec![]),
            (vec![], vec!["a/src.py"], vec![], vec![]),
            (vec![], vec!["a/test_new.py"], vec!["a/src.py"], vec!["a/test_new.py"]),
            (vec!["py:a/test.py::two"], vec!["a/new.py"], vec!["a/new.py"], vec!["a/new.py", "py:a/test.py::two"]),
        ] {
            let keys = |names: Vec<&str>| names.into_iter().map(|name| (name.to_string(), vec![])).collect();
            let picked = Selection { ids: keys(ids), files: keys(files), uncertain: keys(uncertain), ..Selection::default() };
            assert_eq!(unheld_picks(&runners, &receipt, &picked, |f| f != "a/src.py"), expected, "{picked:?}");
        }
    }
}
