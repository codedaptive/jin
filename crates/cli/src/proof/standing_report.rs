//! standing_report: one check's report where its standing on a key decides it (spec s12, what a caller can narrow).
use receipts::{Narrowing, Receipt, Standing};

use super::{owed_report, receipt_report};
use crate::report::{age_text, CheckReport, Verdict};

/// `base` answered from `standing` under `narrowing`, or `None` where the standing does not decide it and the
/// caller answers with its own fallback: when the receipts disagree and no undisputed counted failure answers beside
/// them, when a receipt stands that counts and does not answer (broken, hung, no tests) and no named platform lacks
/// proof, and when none stands and the narrowing has no `here`. A failure that answers beside a dispute answers here as any
/// answer does; reporting the dispute beside it is the caller's. Every answer says whether it counted only receipts
/// made here, and carries the shown receipt's age when the answer depends on it: under `--max-age`, or when the
/// receipt does not count for its age (a `flaky` receipt that answers but does not count for want of `flaky_ok` is
/// answered as it is, with no age). In order: the receipt that answers (unproven when it is in this folder's store only, spec
/// s7); a fresh check's receipt that its age keeps from counting; the named platforms with no proof (`owed_report`);
/// with `here`, no receipt made here.
pub fn standing_report(base: CheckReport, standing: &Standing, narrowing: &Narrowing) -> Option<CheckReport> {
    if standing.dispute.is_some() && standing.answer.is_none() {
        return None;
    }
    let shown = standing.receipt.as_ref().map(|stood| &stood.receipt);
    let base = CheckReport {
        here: narrowing.here.is_some(),
        age_seconds: standing
            .age_ms
            .filter(|_| {
                // An answer that does not count is a `flaky` one where flaky does not count: not an age problem.
                shown.is_some() && (narrowing.max_age_ms.is_some() || (!standing.counts && standing.answer.is_none()))
            })
            .map(|age| age / 1000),
        ..base
    };
    if let Some(answer) = &standing.answer {
        return Some(if answer.in_directory {
            receipt_report(base, &answer.receipt)
        } else {
            store_only(base, &answer.receipt)
        });
    }
    if let Some(receipt) = shown.filter(|_| !standing.counts) {
        let age = age_text(standing.age_ms.unwrap_or_default() / 1000);
        let why = match narrowing.max_age_ms {
            None => format!("a fresh check counts its receipt only under --max-age: receipt {} is {age} old", receipt.id),
            Some(most) => format!("receipt {} is {age} old, older than --max-age {}", receipt.id, age_text(most / 1000)),
        };
        return Some(CheckReport {
            receipt_verdict: Some(Verdict::Receipt(receipt.outcome.verdict)),
            ..named(base, receipt, why)
        });
    }
    if !standing.missing_platforms.is_empty() {
        return Some(owed_report(base, shown, &standing.missing_platforms));
    }
    match (shown, &narrowing.here) {
        (None, Some(here)) => Some(unproven(
            base,
            format!("no receipt for this code made here ({}, with this machine's tool versions)", here.platform),
        )),
        _ => None,
    }
}

fn unproven(base: CheckReport, reason: String) -> CheckReport {
    CheckReport { verdict: Verdict::Unproven, reason: Some(reason), ..base }
}

/// Unproven, naming `receipt` and the platform it was made on.
fn named(base: CheckReport, receipt: &Receipt, reason: String) -> CheckReport {
    CheckReport { receipt: Some(receipt.id.clone()), platform: Some(receipt.platform.clone()), ..unproven(base, reason) }
}

/// Spec s7: a receipt in this folder's store alone never answers: unproven, marked `in_store_only`, none written.
fn store_only(base: CheckReport, receipt: &Receipt) -> CheckReport {
    let why = format!("receipt {} is in this folder's store only: ccjin run writes it into validation/jin/", receipt.id);
    CheckReport { in_store_only: true, ..named(base, receipt, why) }
}
