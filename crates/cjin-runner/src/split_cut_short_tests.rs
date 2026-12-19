// codechi:test zut
use super::split_cut_short;
use cjin_ting::{NotReady, TingError};
use std::collections::{BTreeMap, BTreeSet};

#[test]
fn splits_only_cut_short_batches_left_first() {
    let cut = || Err(TingError::NotReady(NotReady::CutShort("limit".into())));
    let cases = [
        (
            "whole answer", vec!["a", "b"], vec![vec!["a", "b"]],
            vec![Ok(BTreeMap::from([("a".into(), 7)]))],
            Ok((BTreeMap::from([("a".into(), 7)]), BTreeSet::new())),
        ),
        (
            "only x cut", vec!["a", "b", "c", "x"],
            vec![vec!["a", "b", "c", "x"], vec!["a", "b"], vec!["c", "x"], vec!["c"], vec!["x"]],
            vec![cut(), Ok(BTreeMap::from([("a".into(), 1), ("b".into(), 2)])),
                 cut(), Ok(BTreeMap::from([("c".into(), 3)])), cut()],
            Ok((BTreeMap::from([("a".into(), 1), ("b".into(), 2), ("c".into(), 3)]), BTreeSet::from(["x".into()]))),
        ),
        (
            "every name cut", vec!["a", "b", "c"],
            vec![vec!["a", "b", "c"], vec!["a"], vec!["b", "c"], vec!["b"], vec!["c"]],
            vec![cut(); 5],
            Ok((BTreeMap::new(), BTreeSet::from(["a".into(), "b".into(), "c".into()]))),
        ),
        (
            "left error stops right", vec!["a", "b"], vec![vec!["a", "b"], vec!["a"]],
            vec![cut(), Err(TingError::NotReady(NotReady::Missing))],
            Err(TingError::NotReady(NotReady::Missing)),
        ),
        (
            "top error", vec!["a", "b"], vec![vec!["a", "b"]],
            vec![Err(TingError::NotFound)], Err(TingError::NotFound),
        ),
        (
            "empty names", vec![], vec![vec![]], vec![cut()],
            Ok((BTreeMap::new(), BTreeSet::new())),
        ),
    ];
    for (row, names, expected_calls, replies, expected) in cases {
        let mut calls = Vec::new();
        let mut replies = replies.into_iter();
        let names: Vec<_> = names.into_iter().map(String::from).collect();
        let result = split_cut_short(&names, &mut |batch| {
            calls.push(batch.to_vec());
            replies.next().unwrap_or_else(|| panic!("{row}: unexpected batch {batch:?}"))
        });
        assert_eq!(calls, expected_calls, "{row}");
        assert_eq!(result, expected, "{row}");
    }
}
