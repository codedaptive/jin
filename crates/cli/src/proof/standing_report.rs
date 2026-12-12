use receipts::{Narrowing, Receipt, Standing};

use super::{owed_report, receipt_report};
use crate::report::{age_text, CheckReport, Verdict};

pub fn standing_report(base: CheckReport, standing: &Standing, narrowing: &Narrowing, store_stands: bool) -> Option<CheckReport> {
    if standing.dispute.is_some() && standing.answer.is_none() {
        return None;
    }
    let shown = standing.receipt.as_ref().map(|stood| &stood.receipt);
    let base = CheckReport {
        here: narrowing.here.is_some(),
        age_seconds: standing
            .age_ms
            .filter(|_| {
                shown.is_some() && (narrowing.max_age_ms.is_some() || (!standing.counts && standing.answer.is_none()))
            })
            .map(|age| age / 1000),
        ..base
    };
    if let Some(answer) = &standing.answer {
        return Some(if answer.in_directory || store_stands {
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

fn named(base: CheckReport, receipt: &Receipt, reason: String) -> CheckReport {
    CheckReport { receipt: Some(receipt.id.clone()), platform: Some(receipt.platform.clone()), ..unproven(base, reason) }
}

fn store_only(base: CheckReport, receipt: &Receipt) -> CheckReport {
    let why = format!("receipt {} is in this folder's store only: ccjin run writes it into validation/jin/", receipt.id);
    CheckReport { in_store_only: true, ..named(base, receipt, why) }
}
