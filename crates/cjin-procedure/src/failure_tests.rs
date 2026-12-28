// codechi:test zut
use crate::failure::Failure;

#[test]
fn pick_reason_distinguishes_holding_and_unverified_results() {
    for (outcome, holds, reason) in [
        ("fail", true, "fail"),
        ("error", false, "error not shown to hold"),
        ("disputed", false, "disputed not shown to hold"),
        ("unreadable", false, "result Jin cannot read"),
    ] {
        assert_eq!(Failure { outcome: outcome.into(), result_id: holds.then(|| "r".to_string()) }.to_string(), reason);
    }
}
