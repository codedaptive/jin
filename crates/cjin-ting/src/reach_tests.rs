// codechi:test zut
use crate::{NotReady, Note, Reach};
use std::collections::BTreeSet;

#[test]
fn not_ready() {
    let left_out = BTreeSet::from(["skip.rs".into(), "other".into()]);
    for (notes, stale, expected) in [
        (vec![], vec![], None),
        (vec![("incomplete-index", "partial")], vec![], Some(NotReady::Incomplete("partial".into()))),
        (vec![("cut-short", "limit")], vec![], Some(NotReady::CutShort("limit".into()))),
        (vec![("not-run", "busy")], vec![], Some(NotReady::Failed("busy".into()))),
        (vec![("stale", "one"), ("not-run", "first"), ("cut-short", "second")],
            vec!["a.rs"], Some(NotReady::Failed("first".into()))),
        (vec![("stale", "one")], vec!["skip.rs"], None),
        (vec![("stale", "one")], vec!["other/src/a.rs"], None),
        (vec![], vec!["others/b.rs", "other/a.rs", "a.rs", "skip.rs"],
            Some(NotReady::Stale("others/b.rs, a.rs".into()))),
        (vec![("stale", "two pending")], vec![], Some(NotReady::Stale("two pending".into()))),
        (vec![("name-only", "uncertain")], vec![], None),
    ] {
        let reach = Reach {
            notes: notes.into_iter().map(|(kind, detail)| Note { kind: kind.into(), detail: detail.into() }).collect(),
            stale: stale.into_iter().map(String::from).collect(),
            ..Reach::default()
        };
        assert_eq!(reach.not_ready(&left_out), expected, "{reach:?}");
    }
}
