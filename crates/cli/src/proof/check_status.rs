//! check_status: what `tn status` says of one check from the receipts it is given (spec s8); it starts nothing.
use checks::Check;
use receipts::{
    answer_for_key, changed_since, check_cover_rules, check_definition_hash, code_hash, make_key, verdict_label,
    DefinitionHash, Receipt, StoredReceipt,
};
use runners::CoveredCode;

use super::{cover_of, latest_receipt, receipt_report};
use crate::report::{CheckReport, Verdict};

/// `base` answered for `check` on the code it covers now, `covered`, or why that code could not be read. Only a
/// receipt in the shared directory that answers the check's key proves or fails it; every other case is
/// unproven, with the receipt it nearly had and why it does not answer.
pub fn check_status(
    check: &Check,
    base: CheckReport,
    covered: Result<&CoveredCode, &str>,
    candidates: &[StoredReceipt],
) -> CheckReport {
    if check.fresh == Some(true) {
        return unproven(base, Some("a fresh check is never proven by an earlier run: tn run runs it".to_string()));
    }
    let covered = match covered {
        Ok(covered) => covered,
        Err(why) => return unproven(base, Some(why.to_string())),
    };
    let definition = check_definition_hash(check);
    let key = match make_key(&covered.hash, DefinitionHash::Hex(&definition)) {
        Ok(key) => key,
        Err(error) => return unproven(base, Some(format!("tn cannot make this check's key: {error}"))),
    };
    match answer_for_key(candidates, &key) {
        Some(answer) if answer.in_directory => receipt_report(base, &answer.receipt),
        Some(answer) => store_only(base, &answer.receipt),
        None => match latest_receipt(candidates, &definition) {
            Some(latest) => changed(base, &latest.receipt, check, covered),
            None => definition_changed(base, candidates),
        },
    }
}

fn unproven(base: CheckReport, reason: Option<String>) -> CheckReport {
    CheckReport { verdict: Verdict::Unproven, reason, ..base }
}

/// Spec s7: status never answers from this folder's store alone.
fn store_only(base: CheckReport, receipt: &Receipt) -> CheckReport {
    CheckReport {
        receipt: Some(receipt.id.clone()),
        platform: Some(receipt.platform.clone()),
        ..unproven(
            base,
            Some(format!(
                "receipt {} is in this folder's store only: tn run writes it into validation/tensile/",
                receipt.id
            )),
        )
    }
}

/// The check's latest receipt does not answer: its code changed (the changed paths say which), or its verdict
/// is one that never answers. The changed paths are named only when tn's reading of the cover (`cover_of`) hashes
/// to the runners crate's hash: otherwise the list would be taken over other files than the key was. When
/// `cover_of` cannot read the cover (a package it cannot resolve), the reason says so with its error.
fn changed(base: CheckReport, receipt: &Receipt, check: &Check, covered: &CoveredCode) -> CheckReport {
    let named = CheckReport {
        receipt: Some(receipt.id.clone()),
        platform: Some(receipt.platform.clone()),
        receipt_verdict: Some(Verdict::Receipt(receipt.outcome.verdict)),
        ..base
    };
    let cover = match cover_of(check, &covered.entries) {
        Ok(cover) => cover,
        Err(why) => {
            return unproven(named, Some(format!("tn cannot name what changed since receipt {}: {why}", receipt.id)))
        }
    };
    let rules = check_cover_rules(check);
    if code_hash(&cover, &rules) != covered.hash {
        let why = format!(
            "tn cannot name what changed since receipt {}: its reading of the cover and the runners crate's disagree",
            receipt.id
        );
        return unproven(named, Some(why));
    }
    let changed: Vec<String> = changed_since(receipt, &cover, &rules).into_iter().map(|change| change.path).collect();
    let reason = changed.is_empty().then(|| {
        format!(
            "receipt {} is {}, which does not answer: tn run runs the check again",
            receipt.id,
            verdict_label(receipt.outcome.verdict)
        )
    });
    CheckReport { changed, ..unproven(named, reason) }
}

/// No receipt of this definition: the newest receipt at all names the definition that changed; with none, the
/// renderer says there is no receipt for this code.
fn definition_changed(base: CheckReport, candidates: &[StoredReceipt]) -> CheckReport {
    let newest = candidates.iter().max_by(|a, b| {
        (a.receipt.time.started_ms, &a.receipt.id).cmp(&(b.receipt.time.started_ms, &b.receipt.id))
    });
    match newest {
        Some(stored) => CheckReport {
            receipt: Some(stored.receipt.id.clone()),
            ..unproven(base, Some(format!("the check's definition changed since receipt {}", stored.receipt.id)))
        },
        None => unproven(base, None),
    }
}
