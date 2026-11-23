//! check_status: what `tn status` says of one check from the receipts it is given (spec s8); it runs no check.
use checks::{Check, CheckFile};
use receipts::{
    changed_since, check_cover_rules, check_definition_hash_with, check_rules_of, code_hash, make_key,
    signed_standing_for_key, verdict_label, DefinitionHash, Narrowing, Receipt, StoredReceipt,
};
use runners::CoveredCode;

use super::{cover_of, disputed_report, failed_beside_dispute, latest_receipt, standing_report, StatusReads};
use crate::report::{CheckReport, Verdict};

/// `base` answered for `check` on the code it covers now, `covered`, or why that code could not be read, under the
/// caller's `narrowing` (`--here`, `--max-age`). Its key's definition hash is made with `files`, the check files it
/// was read from, so a measure's numbers are in it. Where the check stands on its key (`signed_standing_for_key`,
/// under the check's own rules, counting every receipt whatever its signature) decides it when it can: receipts in
/// the shared directory that disagree on the key, with no undisputed counted failure beside them, answer disputed
/// (`disputed_report`), with the tests `reads.disputed_tests` names and no signature word, since no single receipt
/// stands; else only a receipt in the shared directory that answers proves or fails it (`standing_report`), and a
/// fresh check's receipt counts only under `--max-age`. A failure that answers beside a dispute on another platform
/// still reports the dispute, with the same tests (`failed_beside_dispute`). Every other case is unproven, with the
/// receipt it nearly had and why it does not answer: the receipt the check stands on (so under `--here` it is one
/// made here), else the check's latest receipt of this definition, else the newest receipt at all. For a check marked
/// `signed`, an answer that names the standing receipt carries its signature word, as `reads.signature` gives it; an
/// answer naming another receipt carries none.
pub fn check_status(
    check: &Check,
    files: &[CheckFile],
    base: CheckReport,
    covered: Result<&CoveredCode, &str>,
    candidates: &[StoredReceipt],
    narrowing: &Narrowing,
    reads: &StatusReads<'_>,
) -> CheckReport {
    let base = CheckReport { here: narrowing.here.is_some(), ..base };
    let covered = match covered {
        Ok(covered) => covered,
        Err(why) => return unproven(base, Some(why.to_string())),
    };
    let definition = check_definition_hash_with(check, files);
    let key = match make_key(&covered.hash, DefinitionHash::Hex(&definition)) {
        Ok(key) => key,
        Err(error) => return unproven(base, Some(format!("tn cannot make this check's key: {error}"))),
    };
    let signed = signed_standing_for_key(candidates, &key, &check_rules_of(check), narrowing, reads.signature, false);
    // The standing receipt's signature word, for the answers that name that receipt.
    let stood_base = CheckReport {
        signature: signed.signature.as_ref().filter(|_| check.signed).map(ToString::to_string),
        ..base.clone()
    };
    let standing = signed.standing;
    if let (Some(dispute), None) = (&standing.dispute, &standing.answer) {
        return disputed_report(base, dispute, (reads.disputed_tests)(dispute));
    }
    if let Some(report) = standing_report(stood_base.clone(), &standing, narrowing) {
        return match &standing.dispute {
            Some(dispute) => failed_beside_dispute(report, dispute, (reads.disputed_tests)(dispute)),
            None => report,
        };
    }
    match &standing.receipt {
        Some(stood) => changed(stood_base, &stood.receipt, check, covered),
        None => match latest_receipt(candidates, &definition) {
            Some(latest) => changed(base, &latest.receipt, check, covered),
            None => definition_changed(base, candidates),
        },
    }
}

fn unproven(base: CheckReport, reason: Option<String>) -> CheckReport {
    CheckReport { verdict: Verdict::Unproven, reason, ..base }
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
