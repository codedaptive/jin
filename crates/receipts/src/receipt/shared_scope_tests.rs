use serde_json::json;

use super::fixture_receipt::fixture_receipt;
use super::{shared_scope, Reach, RunScope};

#[test]
fn a_receipt_with_a_reach_member_or_selection_is_reach_and_any_other_is_whole() {
    let reach = || Reach { base: "c0de".into(), tests: vec!["tests/a.rs".into()], base_receipt: json!({}) };
    for (selection, member, expected) in [
        ("all", None, RunScope::Whole),
        ("reach", Some(reach()), RunScope::Reach),
        ("reach", None, RunScope::Reach),
        ("all", Some(reach()), RunScope::Reach),
    ] {
        let mut receipt = fixture_receipt();
        receipt.selection = selection.into();
        receipt.reach = member.clone();
        assert_eq!(shared_scope(&receipt), expected, "selection {selection}, reach {member:?}");
    }
}
