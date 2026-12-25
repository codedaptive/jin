// codechi:test zut
use super::prove_call_kind::prove_call_kind;
use cjin_store::CallKind;

#[test]
fn prove_call_kind_is_none_under_plan_else_prove() {
    for (plan, expected) in [(true, None), (false, Some(CallKind::Prove))] {
        assert_eq!(prove_call_kind(plan), expected, "plan: {plan}");
    }
}
