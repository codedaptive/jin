// codechi:test zut
use crate::ting_failed_name;
use cjin_ting::{NotReady, NotYetWhy, TingError};
use std::collections::BTreeMap;

#[test]
fn ting_failed_name_is_the_first_answer_neither_whole_nor_cut_short() {
    let whole = || Ok(vec!["a/x.rs".to_string()]);
    let cut = || Err(NotReady::CutShort("limit".into()));
    let rows: [(&str, Vec<(&str, Result<Vec<String>, NotReady>)>, Option<TingError>); 7] = [
        ("none_asked", vec![], None),
        ("all_whole", vec![("x", whole()), ("y", whole())], None),
        ("cut_beside_whole", vec![("x", cut()), ("y", whole())], None),
        ("stale_beside_cut", vec![("x", cut()), ("y", Err(NotReady::Stale("a/y.rs".into())))],
            Some(TingError::NotReady(NotReady::Stale("a/y.rs".into())))),
        ("no_index", vec![("x", Err(NotReady::NoIndex))], Some(TingError::NotReady(NotReady::NoIndex))),
        ("first_by_name", vec![("y", Err(NotReady::NoIndex)), ("x", Err(NotReady::NotYet(NotYetWhy::Building)))],
            Some(TingError::NotReady(NotReady::NotYet(NotYetWhy::Building)))),
        ("stopped_at_bound", vec![("x", cut()), ("y", Err(NotReady::Stopped(cjin_ting::StopKind::Bound, "late".into(), None)))],
            Some(TingError::NotReady(NotReady::Stopped(cjin_ting::StopKind::Bound, "late".into(), None)))),
    ];
    let failures: Vec<_> = rows.into_iter().filter(|(_, answers, want)| {
        let answers: BTreeMap<String, Result<Vec<String>, NotReady>> = answers.iter().map(|(n, a)| (n.to_string(), a.clone())).collect();
        ting_failed_name(&answers) != *want
    }).map(|(name, ..)| name).collect();
    assert!(failures.is_empty(), "failed rows: {failures:?}");
}
