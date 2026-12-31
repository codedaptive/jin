use cjin_store::CallKind;

pub(crate) fn prove_call_kind(plan: bool) -> Option<CallKind> {
    (!plan).then_some(CallKind::Prove)
}
