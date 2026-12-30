// codechi:test zut
use super::{depends_on_withdrawal, QueuedReceipt};
use cjin_store::{HeldTest, Receipt};

#[test]
fn receipts_need_their_listing_own_runs_carried_results_and_children() {
    for (kind, node, runs, result, child, blocked) in [
        ("listing", "zone:a", 1..1, "old", "ok", true),
        ("run", "zone:b", 0..1, "old", "ok", true),
        ("parent result", "repo", 1..2, "withdrawn", "ok", true),
        ("child", "repo", 1..2, "old", "blocked", true),
        ("independent", "zone:b", 1..2, "old", "ok", false),
    ] {
        let entry = QueuedReceipt {
            receipt: Receipt {
                node: node.into(), level: "zut".into(), code: "tree".into(), files: Default::default(),
                outside: Default::default(), children: vec![child.into()], complete: true,
                tests: vec![HeldTest { test: "case".into(), result: result.into(), outcome: "pass".into() }],
            },
            kept: vec![], previous: None, runs, left_out: 0, left_files: 0,
        };
        assert_eq!(depends_on_withdrawal(
            &entry, &["zone:a".into()].into(), &[(0, "withdrawn".into())].into(), &["withdrawn"].into(), &["blocked".into()].into(),
        ), blocked, "{kind}");
    }
}
