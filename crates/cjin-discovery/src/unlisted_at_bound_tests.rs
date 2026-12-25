// codechi:test zut
use crate::unlisted_at_bound::unlisted_at_bound;

#[test]
fn names_unlisted_roots_in_walk_order() {
    for (sources, expected) in [
        (
            vec!["s:b".into()],
            "listing was stopped at the bound --within gave this invocation before 1 root was listed: s:b; it is listed on the next call.",
        ),
        (
            vec!["s:b".into(), "s:c".into(), "p:a".into()],
            "listing was stopped at the bound --within gave this invocation before 3 roots were listed: s:b, s:c, p:a; they are listed on the next call.",
        ),
    ] {
        assert_eq!(unlisted_at_bound(&sources), expected);
    }
}
