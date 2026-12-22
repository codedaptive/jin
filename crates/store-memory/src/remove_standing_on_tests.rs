// codechi:test zut
use super::remove_standing_on;
use cjin_store::{HeldTest, Receipt};

#[test]
fn removes_holders_and_their_ancestors_in_place() {
    let proof = |id: &str, test: &str, child: Option<&str>| {
        let receipt = Receipt::new(id.into(), "zut".into(), "h".into(), Default::default(), Default::default(),
            vec![HeldTest { test: test.into(), result: id.into(), outcome: "pass".into() }],
            child.into_iter().map(|c| (c.into(), "pass".into())).collect()).unwrap();
        (id.to_string(), receipt)
    };
    for (tests, removed, remaining) in [
        (vec!["target"], vec!["leaf", "parent", "root"], vec!["z", "a"]),
        (vec![], vec![], vec!["root", "z", "parent", "leaf", "a"]),
    ] {
        let mut receipts = vec![proof("root", "r", Some("parent")), proof("z", "other", None),
            proof("parent", "p", Some("leaf")), proof("leaf", "target", None), proof("a", "another", None)];
        let ids = remove_standing_on(&mut receipts, &tests);
        assert_eq!(ids.into_iter().collect::<Vec<_>>(), removed, "{tests:?}");
        assert_eq!(receipts.into_iter().map(|r| r.0).collect::<Vec<_>>(), remaining, "{tests:?}");
    }
}
