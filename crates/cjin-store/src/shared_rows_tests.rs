// codechi:test zut
use crate::SharedRows;
use cjin_rows::Row;

#[test]
fn shared_rows_preserve_order_and_share_storage() {
    let rows = vec![
        Row { kind: "file".into(), name: "z.rs".into(), hash: "12".into() },
        Row { kind: "file".into(), name: "a.rs".into(), hash: "34".into() },
    ];
    for (case, shared, expected) in [
        ("from vec", SharedRows::from(rows.clone()), rows),
        ("default", SharedRows::default(), vec![]),
    ] {
        assert_eq!(&*shared, expected.as_slice(), "{case}: deref");
        assert!((&shared).into_iter().eq(&expected), "{case}: iteration");
        let clone = shared.clone();
        assert!(std::ptr::eq(shared.as_ptr(), clone.as_ptr()), "{case}: clone");
    }
}
