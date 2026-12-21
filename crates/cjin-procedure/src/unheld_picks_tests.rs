// codechi:test zut
mod unheld_picks {
    use crate::select::Selection;
    use crate::unheld_picks::unheld_picks;
    use cjin_store::HeldTest;

    #[test]
    fn only_unheld_ids_and_files_in_order() {
        let one = "py:a/test.py::one";
        let two = "py:a/test.py::two";
        let file = "a/test.py";
        for (ids, files, uncertain, listing, expected) in [
            (vec![one], vec![], vec![], None, vec![]),
            (vec![two], vec![], vec![], None, vec![two]),
            (vec![], vec![file], vec![], Some(vec![one]), vec![]),
            (vec![], vec![file], vec![], Some(vec![one, two]), vec![file]),
            (vec![], vec![file], vec![], None, vec![file]),
            (vec![], vec!["a/"], vec![], None, vec!["a/"]),
            (vec![], vec!["a/new.py"], vec![], None, vec!["a/new.py"]),
            (vec![], vec![], vec![file], Some(vec![one]), vec![]),
            (vec![], vec![], vec![file], Some(vec![one, two]), vec![file]),
            (vec![], vec![], vec![file], None, vec![file]),
            (vec![], vec![], vec!["a/new.py"], None, vec!["a/new.py"]),
            (vec![], vec![], vec![], None, vec![]),
            (vec![], vec!["a/src.py"], vec![], None, vec![]),
            (vec![], vec!["a/test_new.py"], vec!["a/src.py"], None, vec!["a/test_new.py"]),
            (vec![two], vec!["a/new.py"], vec!["a/new.py"], None, vec!["a/new.py", two]),
        ] {
            let keys = |names: Vec<&str>| names.into_iter().map(|name| (name.to_string(), vec![])).collect();
            let held = HeldTest { test: one.into(), result: "r".into(), outcome: "pass".into() };
            let picked = Selection {
                held: [(one.into(), held)].into(), ids: keys(ids), files: keys(files), uncertain: keys(uncertain), ..Selection::default()
            };
            let actual = unheld_picks(&picked, |f| f != "a/src.py", |_| {
                Ok(listing.clone().map(|tests| tests.into_iter().map(String::from).collect()))
            }).unwrap();
            assert_eq!(actual.into_iter().collect::<Vec<_>>(), expected, "{picked:?} {listing:?}");
        }
    }
}
