use serde_json::json;

use super::fixture_receipt::fixture_receipt;
use super::{shared_scope, Reach, RunScope};

#[test]
fn a_receipt_reads_as_only_reach_or_whole_from_its_own_text() {
    let reach = || Some(Reach {
        base: "c0de".into(),
        tests: vec!["tests/a.rs".into()],
        base_receipt: json!({}),
        completeness: Vec::new(),
    });
    let only = || Some(vec!["t::a".to_owned()]);
    // Each row: selection, reach member, only names, expected scope (spec s7 store table, s13).
    for (selection, member, names, expected) in [
        ("all", None, None, RunScope::Whole),
        ("reach", reach(), None, RunScope::Reach),
        ("reach", None, None, RunScope::Reach),
        ("all", reach(), None, RunScope::Reach),
        ("only", None, only(), RunScope::Only),
        ("only", None, None, RunScope::Only),
        ("all", None, only(), RunScope::Only),
    ] {
        let mut receipt = fixture_receipt();
        receipt.selection = selection.into();
        receipt.reach = member.clone();
        receipt.only = names.clone();
        assert_eq!(shared_scope(&receipt), expected, "selection {selection}, reach {member:?}, only {names:?}");
    }
}
