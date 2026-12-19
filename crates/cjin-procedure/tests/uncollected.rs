// codechi:test rit
mod stand_ins;
use cjin_runner::Uncollected;
use cjin_store::Receipts;
use stand_ins::{id, ran, Repo};

macro_rules! collection_cases {
    ($($name:ident: ($edit:expr, $reach:expr, $full:expr, $exit:expr)),+ $(,)?) => {
        $(#[test]
        fn $name() {
            let mut repo = Repo::new();
            let file = "a/test_three.py";
            repo.outcomes.remove(&id(file));
            repo.uncollected.insert("py:a".into(), vec![Uncollected {
                path: file.into(), output: "ImportError: absent_dependency".into(),
            }]);
            repo.edit("a/src.py", "2");
            if $edit { repo.declare(file, "zut", false); }
            if $reach { repo.reaches.get_mut("a/src.py").unwrap().push(file.into()); }
            let (report, result) = repo.prove("zut", Some("a"), false, $full);
            assert!(result.is_ok(), "{result:?}");
            assert_eq!(ran(&report), ["py:a/test_one.py::test_one"]);
            assert_eq!(report.exit, $exit, "{}", report.text());
            assert_eq!(report.text().matches(file).count(), 1, "{}", report.text());
            assert_eq!(report.text().matches("absent_dependency").count(), 1);
            assert!(!repo.store.latest_receipt("zone:a", "zut").unwrap().unwrap().complete);
        })+
    };
}

collection_cases! {
    unrelated: (false, false, false, 0),
    edited: (true, false, false, 1),
    reached: (false, true, false, 1),
    wide: (false, false, true, 1),
}
