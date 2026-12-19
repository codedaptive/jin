// codechi:test zut
use crate::left_by::left_by;
use cjin_rows::ABSENT;
use cjin_store::Receipt;
use std::collections::BTreeMap;

#[test]
fn only_absent_files_held_now_in_path_order() {
    let receipt = Receipt {
        node: "zone:a".into(), level: "zut".into(), code: "hash".into(), complete: false,
        files: BTreeMap::from([("z".into(), ABSENT.into()), ("a".into(), ABSENT.into()), ("b".into(), "old".into())]),
        outside: BTreeMap::new(), tests: vec![], children: vec![],
    };
    for (files, expected) in [
        (vec![("z", "v"), ("b", "new"), ("a", "v")], vec!["a", "z"]),
        (vec![("a", ABSENT), ("z", "v")], vec!["z"]),
        (vec![("other", "v")], vec![]),
    ] {
        let now = files.into_iter().map(|(f, s)| (f.into(), s.into())).collect();
        assert_eq!(left_by(&receipt, &now), expected, "{now:?}");
    }
}
