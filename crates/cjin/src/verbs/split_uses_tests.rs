// codechi:test zut
use super::split_uses::split_uses;

#[test]
fn separates_sure_from_name_only_uses() {
    for (files, names, sure, name_only) in [
        (vec!["a.rs"], vec![], vec!["a.rs"], vec![]),
        (vec!["b.rs"], vec!["b.rs"], vec![], vec!["b.rs"]),
        (vec![], vec!["c.rs"], vec![], vec!["c.rs"]),
        (vec![], vec![], vec![], vec![]),
    ] {
        let tests = files.iter().map(|file| (file.to_string(), None)).collect();
        let uncertain = names.iter().map(ToString::to_string).collect();
        let reach = cjin_ting::Reach { tests, uncertain, ..Default::default() };
        let expected = (sure.into_iter().map(String::from).collect(), name_only.into_iter().map(String::from).collect());
        assert_eq!(split_uses(reach), expected, "tests={files:?}, uncertain={names:?}");
    }
}
