// codechi:test zut
use crate::{NotReady, Note, Reach};
use std::collections::BTreeSet;

#[test]
fn not_ready_where() {
    let left_out = BTreeSet::from(["skip.rs".to_string()]);
    let counts = |path: &str| !path.starts_with("outside/");
    for (notes, stale, expected) in [
        (vec![], vec!["outside/a.rs"], None),
        (vec![("stale", "1 file differs on disk from the index: outside/a.rs")], vec![], None),
        (vec![("stale", "pending: outside/a.rs, skip.rs")], vec![], None),
        (vec![("stale", "2 files differ on disk from the index: outside/a.rs, in/b.rs")], vec!["outside/c.rs"],
            Some(NotReady::Stale("in/b.rs".into()))),
        (vec![], vec!["outside/a.rs", "in/b.rs", "skip.rs"], Some(NotReady::Stale("in/b.rs".into()))),
        (vec![("stale", "6 files differ on disk from the index: outside/a.rs, +5 more")], vec![],
            Some(NotReady::Stale("6 files differ on disk from the index: outside/a.rs, +5 more".into()))),
        (vec![("stale", "outside/a.rs"), ("incomplete-index", "partial")], vec!["outside/b.rs"],
            Some(NotReady::Incomplete("partial".into()))),
        (vec![("stale", "outside/a.rs"), ("cut-short", "limit")], vec!["outside/b.rs"],
            Some(NotReady::CutShort("limit".into()))),
        (vec![("stale", "outside/a.rs"), ("not-run", "busy")], vec!["outside/b.rs"],
            Some(NotReady::Failed("busy".into()))),
    ] {
        let reach = Reach {
            notes: notes.into_iter().map(|(kind, detail)| Note { kind: kind.into(), detail: detail.into() }).collect(),
            stale: stale.into_iter().map(String::from).collect(),
            ..Reach::default()
        };
        assert_eq!(reach.not_ready_where(&left_out, counts), expected, "{reach:?}");
    }
}
