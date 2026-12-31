// codechi:test zut
use super::merge_unmet;
use crate::calls::unmet::{unread_result, KEPT_RESULT, PRUNE_REMOVED};
use ccsrv_db::persistence_kit::TypedValue::{Int, Text};
use cjin_store::UnreadKind;

#[test]
fn a_later_removal_supersedes_kept_for_the_same_result_only() {
    let named = |serial, meaning: &'static str, reason: &str| {
        unread_result(Some(Text("r".into())), Some(Int(serial)), "a", meaning, reason)
    };
    let kind = |serial, meaning| UnreadKind::ResultRecord { id: Some("r".into()), serial: Some(serial), meaning };
    for (case, first, second, expected) in [
        ("kept then removed", KEPT_RESULT, PRUNE_REMOVED, PRUNE_REMOVED),
        ("removed then kept", PRUNE_REMOVED, KEPT_RESULT, PRUNE_REMOVED),
        ("kept twice", KEPT_RESULT, KEPT_RESULT, KEPT_RESULT),
    ] {
        let mut met = Vec::new();
        merge_unmet(&mut met, vec![named(1, first, "its id cannot be read"), named(2, first, "its time cannot be read")]);
        merge_unmet(&mut met, vec![named(1, second, "it has no kind")]);
        let found: Vec<_> = met.into_iter().map(|unmet| (unmet.unread.kind, unmet.unread.reason)).collect();
        assert_eq!(found, [
            (kind(1, expected), "it has no kind; its id cannot be read".to_string()),
            (kind(2, first), "its time cannot be read".to_string()),
        ], "{case}");
    }
}
