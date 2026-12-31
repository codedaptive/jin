// codechi:test rit
mod stand_ins;
use stand_ins::{ran, Repo};

macro_rules! listing_cases {
    ($($name:ident: $build:expr),+ $(,)?) => {
        $(#[test]
        fn $name() {
            let mut repo = Repo::new();
            for map in [&mut repo.states, &mut repo.base] {
                map.insert("a/data/x.py".into(), "1".into());
            }
            let test = "py:a/test_one.py::test_one";
            repo.compiled.insert(test.into(), vec!["a/src.py".into()]);
            if $build {
                repo.built_lists.insert(test.into(), vec!["a/data".into()]);
            } else {
                repo.lists.insert(test.into(), vec!["a/data".into()]);
            }
            let (first, proved) = repo.prove("zut", Some("a"), false, true);
            assert!(proved.is_ok(), "{proved:?} {}", first.text());
            assert!(ran(&first).iter().any(|t| t == test), "{}", first.text());

            repo.edit("a/data", "2");
            repo.edit("a/data/y.py", "1");
            let (report, proved) = repo.prove("zut", Some("a"), false, false);
            assert!(proved.is_ok(), "{proved:?} {}", report.text());
            assert_eq!(ran(&report).iter().any(|t| t == test), !$build, "{}", report.text());
            if $build {
                let receipt = cjin_store::Receipts::latest_receipt(&repo.store, "zone:a", "zut").unwrap().expect("a receipt");
                assert!(receipt.tests.iter().any(|t| t.test == test && t.outcome == "pass"), "{}", report.text());
                assert_eq!(report.exit, 0, "{}", report.text());
            }
        })+
    };
}

listing_cases! {
    run_time_read: false,
    build_listing: true,
}
