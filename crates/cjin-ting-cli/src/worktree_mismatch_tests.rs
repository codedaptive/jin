// codechi:test zut
use crate::{status_gap::StatusGap, worktree_mismatch::worktree_mismatch};
use cjin_ting::NotReady;
use serde_json::json;

#[test]
fn only_an_object_names_another_worktree() {
    let unknown = Some((NotReady::Incomplete("ccting status gave a state Jin does not know: raw answer".into()), StatusGap::Unread));
    for (status, expected) in [
        (json!({}), None),
        (json!({"worktreeMismatch": null}), None),
        (json!({"worktreeMismatch": false}), None),
        (json!({"worktreeMismatch": {"indexRoot": "/elsewhere/main"}}), Some((NotReady::NoIndex, StatusGap::Read))),
        (json!({"worktreeMismatch": {"indexRoot": 7}}), Some((NotReady::NoIndex, StatusGap::Read))),
        (json!({"worktreeMismatch": true}), unknown.clone()),
        (json!({"worktreeMismatch": "x"}), unknown),
    ] {
        assert_eq!(worktree_mismatch(&status, "raw answer"), expected, "{status}");
    }
}
