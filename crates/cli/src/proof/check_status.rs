//! check_status: what `ccjin status` says of one check from the receipts it is given (spec s8); it runs no check.
use checks::{Check, CheckFile};
use receipts::{
    changed_since, check_cover_rules, check_definition_hash_with, check_rules_of, code_hash, flaky_counts, make_key,
    standing_for_key, unmatched_for_key, verdict_answers, verdict_label, whole_check_receipt, DefinitionHash, Here,
    Narrowing, Receipt, ReceiptKey, StoredReceipt, Verdict as ReceiptVerdict,
};

use super::answered_by::answered_by;
use super::{cover_of, disputed_report, failed_beside_dispute, latest_receipt, standing_report, StatusReads};
use crate::report::{mismatch_text, CheckReport, OtherReceipt, Verdict};

/// `base` answered for `check` on the code it covers now, by its covered-code `hash`, or why that code could not be
/// read, under the caller's `narrowing` (by default this machine's platform and tools; receipts' lookup also requires
/// a valid build signature). The key's definition hash is made with `files`, so a measure's numbers are in it; the
/// report says whether `flaky` counts (`flaky_counts`). Where the check stands on its key (`standing_for_key`, under
/// its own rules and `narrowing`) decides it when it can, the whole check's receipt across its named platforms
/// (`whole_check_receipt`: a named platform's `failed`, else `flaky` where flaky does not count, else this machine's)
/// as its answer. Receipts that disagree on the key, with no counted failure beside them, answer disputed
/// (`disputed_report`), with the tests `reads.disputed_tests` names; else only a receipt in the shared directory that
/// answers proves or fails it (`standing_report`), and a fresh check's receipt counts only under `--max-age`. A failure
/// beside a dispute on another platform still reports the dispute (`failed_beside_dispute`). Every other case is
/// unproven, with the receipt it nearly had and why it does not answer: the receipt the check stands on, else its
/// latest receipt of this definition, else the newest at all, else none made here, naming what differs where one of
/// the key was made elsewhere. No answer carries the "made here" note: counting only this machine's receipts is the
/// status default. Once the key is made, every report lists each other named platform's newest receipt beside the
/// answer (`others`, from `standing.others`).
pub fn check_status(
    check: &Check,
    files: &[CheckFile],
    base: CheckReport,
    hash: Result<&str, &str>,
    candidates: &[StoredReceipt],
    narrowing: &Narrowing,
    reads: &StatusReads<'_>,
) -> CheckReport {
    let rules = check_rules_of(check);
    let base = CheckReport { flaky_counts: flaky_counts(&rules, narrowing), ..base };
    let hash = match hash {
        Ok(hash) => hash,
        Err(why) => return unproven(base, Some(why.to_string())),
    };
    let definition = check_definition_hash_with(check, files);
    let key = match make_key(hash, DefinitionHash::Hex(&definition)) {
        Ok(key) => key,
        Err(error) => return unproven(base, Some(format!("ccjin cannot make this check's key: {error}"))),
    };
    let standing = standing_for_key(candidates, &key, &rules, narrowing);
    let others = standing.others.iter().map(|other| OtherReceipt {
        platform: other.receipt.platform.clone(),
        verdict: other.receipt.outcome.verdict,
        receipt: other.receipt.id.clone(),
    });
    let base = CheckReport { others: others.collect(), ..base };
    let whole = whole_check_receipt(&standing, &rules, narrowing)
        .filter(|whole| verdict_answers(whole.receipt.outcome.verdict))
        .cloned();
    if let (Some(dispute), false) =
        (&standing.dispute, whole.as_ref().is_some_and(|w| w.receipt.outcome.verdict == ReceiptVerdict::Failed))
    {
        return disputed_report(base, dispute, (reads.disputed_tests)(dispute));
    }
    let standing = answered_by(standing, whole, narrowing.now_ms);
    // `here` is left out so the report shows no "made here" note and falls back to what changed below.
    if let Some(report) = standing_report(base.clone(), &standing, &Narrowing { here: None, ..narrowing.clone() }) {
        return match &standing.dispute {
            Some(dispute) => failed_beside_dispute(report, dispute, (reads.disputed_tests)(dispute)),
            None => report,
        };
    }
    match &standing.receipt {
        Some(stood) => changed(base, &stood.receipt, check, hash, reads),
        None => match latest_receipt(candidates, &definition) {
            Some(latest) => changed(base, &latest.receipt, check, hash, reads),
            None => definition_changed(base, candidates, &key, narrowing.here.as_ref(), || (reads.anywhere)(check)),
        },
    }
}

fn unproven(base: CheckReport, reason: Option<String>) -> CheckReport {
    CheckReport { verdict: Verdict::Unproven, reason, ..base }
}

/// The check's latest receipt does not answer: its code changed (the changed paths say which), or its verdict
/// is one that never answers. A receipt on the same covered-code `hash` has no changed paths and the does-not-answer
/// reason, and reads no entries: on equal hashes no file can differ. Only a receipt on other code reads the folder's
/// entries (`reads.entries`) to name the changed paths, and names them only when ccjin's reading of the cover
/// (`cover_of`) hashes to the runners crate's `hash`: otherwise the list would be taken over other files than the key
/// was. When the entries cannot be read, or `cover_of` cannot read the cover (a package it cannot resolve), the
/// reason says so with its error.
fn changed(base: CheckReport, receipt: &Receipt, check: &Check, hash: &str, reads: &StatusReads<'_>) -> CheckReport {
    let named = CheckReport {
        receipt: Some(receipt.id.clone()),
        platform: Some(receipt.platform.clone()),
        receipt_verdict: Some(Verdict::Receipt(receipt.outcome.verdict)),
        ..base
    };
    if receipt.code.before == hash {
        return CheckReport { changed: Vec::new(), ..unproven(named, Some(does_not_answer(receipt))) };
    }
    let cover = match (reads.entries)(check).and_then(|entries| cover_of(check, entries)) {
        Ok(cover) => cover,
        Err(why) => {
            return unproven(named, Some(format!("ccjin cannot name what changed since receipt {}: {why}", receipt.id)))
        }
    };
    let rules = check_cover_rules(check);
    if code_hash(&cover, &rules) != hash {
        let why = format!(
            "ccjin cannot name what changed since receipt {}: its reading of the cover and the runners crate's disagree",
            receipt.id
        );
        return unproven(named, Some(why));
    }
    let changed: Vec<String> = changed_since(receipt, &cover, &rules).into_iter().map(|change| change.path).collect();
    let reason = changed.is_empty().then(|| does_not_answer(receipt));
    CheckReport { changed, ..unproven(named, reason) }
}

fn does_not_answer(receipt: &Receipt) -> String {
    let verdict = verdict_label(receipt.outcome.verdict);
    format!("receipt {} is {verdict}, which does not answer: ccjin run runs the check again", receipt.id)
}

/// No receipt of this definition: the newest receipt at all names the definition that changed. With none, under `here`
/// the newest of `key` from any platform and tools (`anywhere`, by `unmatched_for_key`) is named with its verdict and
/// what differs, else the reason says none was made here, naming this platform; without `here` none is named.
fn definition_changed(
    base: CheckReport,
    candidates: &[StoredReceipt],
    key: &ReceiptKey,
    here: Option<&Here>,
    anywhere: impl FnOnce() -> Vec<StoredReceipt>,
) -> CheckReport {
    let newest = candidates.iter().max_by(|a, b| {
        (a.receipt.time.started_ms, &a.receipt.id).cmp(&(b.receipt.time.started_ms, &b.receipt.id))
    });
    if let Some(stored) = newest {
        let why = format!("the check's definition changed since receipt {}", stored.receipt.id);
        return CheckReport { receipt: Some(stored.receipt.id.clone()), ..unproven(base, Some(why)) };
    }
    let Some(here) = here else { return unproven(base, None) };
    let Some((answer, mismatch)) = unmatched_for_key(&anywhere(), key, here) else {
        let why = format!("no receipt for this code made here ({}, with this machine's tool versions)", here.platform);
        return unproven(base, Some(why));
    };
    let (id, verdict) = (answer.receipt.id, verdict_label(answer.receipt.outcome.verdict));
    let why = format!("no receipt for this code made here: receipt {id} ({verdict}) {}", mismatch_text(&mismatch));
    CheckReport { receipt: Some(id), ..unproven(base, Some(why)) }
}
