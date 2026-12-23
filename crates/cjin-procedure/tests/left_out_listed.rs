// codechi:test rit
mod stand_ins;
use cjin_store::Receipts;
use stand_ins::{ran, Repo};

macro_rules! listed_folder_cases {
    ($($name:ident: ($stored:expr, $sparse:expr, $left_out:expr)),+ $(,)?) => {
        $(#[test]
        fn $name() {
            let mut repo = Repo::new();
            for map in [&mut repo.states, &mut repo.base] {
                map.insert("a/data/x.py".into(), "1".into());
                map.insert("a/data/y.py".into(), "1".into());
            }
            let test = "py:a/test_one.py::test_one";
            repo.lists.insert(test.into(), vec!["a/data".into()]);
            if $stored {
                let (first, proved) = repo.prove("zut", Some("a"), false, true);
                assert!(proved.is_ok(), "{proved:?} {}", first.text());
                assert!(ran(&first).iter().any(|t| t == test), "{}", first.text());
            }
            let before = repo.store.latest_receipt("zone:a", "zut").unwrap().map(|receipt| receipt.id());
            repo.sparse = $sparse.map(String::from).to_vec();
            repo.edit("a/src.py", "2");
            let (report, proved) = repo.prove("zut", Some("a"), false, false);
            assert!(proved.is_ok(), "{proved:?} {}", report.text());
            assert_eq!(report.exit, if $left_out { 4 } else { 0 }, "{}", report.text());
            if $left_out {
                assert_eq!(report.left_out, [(test.to_string(), "a/data".to_string())], "{}", report.text());
                assert!(!ran(&report).iter().any(|t| t == test), "{}", report.text());
                assert_eq!(repo.store.latest_receipt("zone:a", "zut").unwrap().map(|receipt| receipt.id()), before, "{}", report.text());
            } else {
                assert!(report.left_out.is_empty(), "{}", report.text());
                assert!(ran(&report).iter().any(|t| t == test), "{}", report.text());
            }
        })+
    };
}

listed_folder_cases! {
    stored_list_wholly_left_out: (true, ["a/data/x.py", "a/data/y.py"], true),
    stored_list_partly_left_out: (true, ["a/data/x.py"], false),
    new_list_wholly_left_out: (false, ["a/data/x.py", "a/data/y.py"], true),
}
