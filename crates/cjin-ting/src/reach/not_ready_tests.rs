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
        (vec![("stale", "one")], vec!["skip.rs"], Some(NotReady::Stale("one".into()))),
        (vec![("stale", "one")], vec!["other/src/a.rs"], Some(NotReady::Stale("one".into()))),
        (vec![("stale", "two pending")], vec!["a.rs"], Some(NotReady::Stale("two pending".into()))),
        (vec![("stale", "7 files differ on disk from the index: skip.rs, a.rs, +5 more")], vec!["skip.rs"],
            Some(NotReady::Stale("7 files differ on disk from the index: skip.rs, a.rs, +5 more".into()))),
        (vec![("stale", "1 file differs on disk from the index: other/x.rs")], vec!["skip.rs"], None),
        (vec![("stale", "pending: a.rs")], vec!["a.rs", "b.rs"], Some(NotReady::Stale("a.rs, b.rs".into()))),
        (vec![], vec!["others/b.rs", "other/a.rs", "a.rs", "skip.rs"],
            Some(NotReady::Stale("others/b.rs, a.rs".into()))),
        (vec![("stale", "two pending")], vec![], Some(NotReady::Stale("two pending".into()))),
        (vec![("stale", "2 files differ on disk from the index")], vec![],
            Some(NotReady::Stale("2 files differ on disk from the index".into()))),
        (vec![("stale", "2 files differ on disk from the index: ")], vec![],
            Some(NotReady::Stale("2 files differ on disk from the index: ".into()))),
        (vec![("stale", "3 files differ on disk from the index: a.rs, a.rs, skip.rs")], vec![],
            Some(NotReady::Stale("3 files differ on disk from the index: a.rs, a.rs, skip.rs".into()))),
        (vec![("stale", "3 files differ on disk from the index: skip.rs, other/a.rs")], vec![],
            Some(NotReady::Stale("3 files differ on disk from the index: skip.rs, other/a.rs".into()))),
        (vec![("stale", "4 files differ on disk from the index: skip.rs, a.rs")], vec![],
            Some(NotReady::Stale("4 files differ on disk from the index: skip.rs, a.rs".into()))),
        (vec![("stale", "2 files differ on disk from the index: skip.rs, other/a.rs")], vec![], None),
        (vec![("stale", "3 files differ on disk from the index: skip.rs, a.rs, others/b.rs")], vec![],
            Some(NotReady::Stale("a.rs, others/b.rs".into()))),
        (vec![("stale", "7 files differ on disk from the index: skip.rs, other/a.rs, other/b.rs, other/c.rs, other/d.rs, +2 more")], vec![],
            Some(NotReady::Stale("7 files differ on disk from the index: skip.rs, other/a.rs, other/b.rs, other/c.rs, other/d.rs, +2 more".into()))),
        (vec![("stale", "1 file differs on disk from the index: other/deep/x.rs")], vec![], None),
        (vec![("stale", "pending: skip.rs")], vec![], None),
        (vec![("stale", "pending: skip.rs, a.rs")], vec![], Some(NotReady::Stale("a.rs".into()))),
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
