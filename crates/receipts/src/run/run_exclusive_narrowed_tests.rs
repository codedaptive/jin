use crate::lookup::Narrowing;
use crate::receipt::seal_receipt_built;
use crate::run_exclusive_cases::{output, waiter_after};

use super::{RunAnswer, RunOutput};

/// The shared `output(1)`, its receipt sealed with `build` when one is given.
fn holder(build: Option<&str>) -> RunOutput {
    let mut out = output(1);
    if let Some(build) = build {
        out.sealed = seal_receipt_built(out.sealed.receipt, build);
    }
    out
}

#[test]
fn waiting_caller_only_accepts_a_holder_receipt_admitted_by_narrowing() {
    let build_one = Narrowing { build: Some("build-one".into()), ..Narrowing::default() };
    let cases = [
        ("different build", holder(Some("build-two")), build_one.clone(), false),
        ("unsigned under build", holder(None), build_one.clone(), false),
        ("matching build", holder(Some("build-one")), build_one, true),
        ("unsigned under default", holder(None), Narrowing::default(), true),
    ];
    for (case, holder, narrowing, answered) in cases {
        let holder_id = holder.sealed.receipt.id.clone();
        let (answer, own_id, calls) = waiter_after(holder, &narrowing);
        if answered {
            assert_eq!(calls, 0, "{case}");
            assert!(matches!(answer, RunAnswer::AnsweredByFirst(receipt) if receipt.id == holder_id), "{case}");
        } else {
            assert_eq!(calls, 1, "{case}");
            assert!(matches!(answer, RunAnswer::Ran { receipt, .. } if receipt.id == own_id), "{case}");
        }
    }
}
