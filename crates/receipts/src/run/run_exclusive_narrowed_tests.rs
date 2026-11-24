use std::collections::BTreeMap;

use crate::lookup::Narrowing;
use crate::platform::Here;
use crate::receipt::{seal_receipt, seal_receipt_built};
use crate::run_exclusive_cases::{output, waiter_after};

use super::{RunAnswer, RunOutput};

/// The shared output, its receipt sealed with `build` when one is given.
fn holder(started: u64, build: Option<&str>) -> RunOutput {
    let mut out = output(started);
    if let Some(build) = build {
        out.sealed = seal_receipt_built(out.sealed.receipt, build);
    }
    out
}

/// The shared output (platform `linux-x86_64`), its unsigned receipt recording cargo at `cargo`.
fn holder_with_cargo(started: u64, cargo: &str) -> RunOutput {
    let mut out = output(started);
    let mut receipt = out.sealed.receipt;
    receipt.tools = BTreeMap::from([("cargo".to_owned(), cargo.to_owned())]);
    out.sealed = seal_receipt(receipt);
    out
}

/// A `--here` narrowing for platform `linux-x86_64` with cargo at `cargo`.
fn here_with_cargo(cargo: &str) -> Narrowing {
    let tools = BTreeMap::from([("cargo".to_owned(), cargo.to_owned())]);
    Narrowing { here: Some(Here { platform: "linux-x86_64".into(), tools }), ..Narrowing::default() }
}

#[test]
fn waiting_caller_only_accepts_a_holder_receipt_admitted_by_narrowing() {
    let build_one = Narrowing { build: Some("build-one".into()), ..Narrowing::default() };
    let cases = [
        ("different build", vec![holder(1, Some("build-two"))], build_one.clone(), false),
        ("unsigned under build", vec![holder(1, None)], build_one.clone(), false),
        ("matching build", vec![holder(1, Some("build-one"))], build_one.clone(), true),
        ("unsigned under default", vec![holder(1, None)], Narrowing::default(), true),
        ("newer refused build shadows admitted holder", vec![holder(1, Some("build-one")),
            holder(2, Some("build-two"))], build_one, false),
        ("here with other tool versions", vec![holder_with_cargo(1, "1.80.0")], here_with_cargo("1.81.0"), false),
        ("here with the same tool versions", vec![holder_with_cargo(1, "1.80.0")], here_with_cargo("1.80.0"), true),
    ];
    for (case, holders, narrowing, answered) in cases {
        let holder_id = holders[0].sealed.receipt.id.clone();
        let (answer, own_id, calls) = waiter_after(&holders, &narrowing);
        if answered {
            assert_eq!(calls, 0, "{case}");
            assert!(matches!(answer, RunAnswer::AnsweredByFirst(receipt) if receipt.id == holder_id), "{case}");
        } else {
            assert_eq!(calls, 1, "{case}");
            assert!(matches!(answer, RunAnswer::Ran { receipt, .. } if receipt.id == own_id), "{case}");
        }
    }
}
